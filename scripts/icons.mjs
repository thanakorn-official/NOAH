// Makes the icon files of every program from the logos in packages/ui/src/marks.ts:
//   pnpm icons            all programs that are on this computer
//   pnpm icons deck cast  only these
import { Resvg } from "@resvg/resvg-js";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { drawMark } from "../packages/ui/src/marks.ts";
import { drawMoai } from "../packages/ui/src/moai.ts";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

const drawn = (svg, size) => new Resvg(svg, { fitTo: { mode: "width", value: size } }).render();
const render = (name, size) => drawn(drawMark(name), size);
const png = (name, size) => render(name, size).asPng();

/** For Android and iOS, which cut the shape themselves: the sign on its colour, up to the edges. */
const full = (name, size) => drawn(drawMark(name, { full: true }), size).asPng();
/** The same with a smaller sign, which stays whole where the launcher cuts a circle. */
function inCircle(name, size) {
  const [ground, sign] = [/^(<svg[^>]*>(?:<path fill="[^"]*" d="[^"]*"\/>){2})/, /<\/svg>$/];
  const svg = drawMark(name, { full: true });
  if (!ground.test(svg)) throw new Error(`${name}: the logo is drawn in another way now`);
  return drawn(svg.replace(ground, '$1<g transform="translate(512 512) scale(.66) translate(-512 -512)">').replace(sign, "</g></svg>"), size).asPng();
}
/** The statue, for the windows that are not web pages. */
const statue = (name, size) => drawn(drawMoai(name), size).asPng();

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

/** KeepTang is also a phone app: Flutter keeps a file for every system and size. */
function keeptang() {
  const folder = join(root, "Extensions/KeepTang");
  const files = { "assets/Logo.png": () => png("keeptang", 1024), "assets/LogoStone.png": () => full("keeptang", 1024), "windows/runner/resources/app_icon.ico": () => ico("keeptang"), "web/favicon.png": () => png("keeptang", 16) };
  for (const [file, make] of Object.entries(tauri("keeptang"))) files[`desktop/${file}`] = make;
  // Android 12 and later show a circle of two thirds of the splash picture.
  const inCircle = (size) => drawn(drawMark("keeptang").replace('viewBox="0 0 1024 1024"', 'viewBox="-398 -398 1820 1820"'), size).asPng();
  // Android colours this one itself: only its shape counts.
  const shape = (size) => drawn('<svg xmlns="http://www.w3.org/2000/svg" viewBox="120 120 784 784"><path fill="#fff" fill-rule="evenodd" d="M288 330H736A92 92 0 0 1 828 422V440H682A122 122 0 0 0 682 684H828V702A92 92 0 0 1 736 794H288A92 92 0 0 1 196 702V422A92 92 0 0 1 288 330Z"/><circle cx="692" cy="562" r="52" fill="#fff"/><path d="M284 268H660" stroke="#fff" stroke-width="72" stroke-linecap="round"/></svg>', size).asPng();
  const kinds = [
    [/ic_launcher_monochrome\.png$/, shape], [/ic_launcher_foreground\.png$/, (size) => full("keeptang", size)], [/android12splash\.png$/, inCircle],
    [/(AppIcon\.appiconset\/Icon-App-.*|Icon-maskable-\d+)\.png$/, (size) => full("keeptang", size)],
    [/(\/splash|keeptang_receipt|LaunchImage[\w@]*|(light|dark)-\dx|app_icon_\d+|Icon-\d+)\.png$/, (size) => png("keeptang", size)],
  ];
  for (const part of ["android/app/src/main/res", "ios/Runner/Assets.xcassets", "macos/Runner/Assets.xcassets", "web/icons", "web/splash"]) {
    if (!existsSync(join(folder, part))) continue;
    for (const name of readdirSync(join(folder, part), { recursive: true })) {
      const file = `${part}/${name.replaceAll("\\", "/")}`;
      const [, make] = kinds.find(([pattern]) => pattern.test(file)) ?? [];
      // As large as the one that is there; its width is in bytes 16 to 19 of a PNG.
      if (make) files[file] = () => make(readFileSync(join(folder, file)).readUInt32BE(16));
    }
  }
  return files;
}

const PROGRAMS = {
  noah: [".", { ...tauri("noah"), "src-tauri/icons/tray.png": () => png("noah", 32) }],
  keeptang: ["Extensions/KeepTang", keeptang()],
  chat: ["Extensions/chat", tauri("chat")],
  deck: ["Extensions/deck", {
    ...tauri("deck"),
    "web/public/icon.png": () => png("deck", 512),
    "android/res/drawable-nodpi/moai.png": () => statue("deck", 384),
    "android/res/drawable-nodpi/front.png": () => full("deck", 432),
    "android/res/mipmap-xxhdpi/icon.png": () => png("deck", 144),
  }],
  workspace: ["Extensions/workspace", tauri("workspace")],
  microphone: ["Toolkits/Microphone", {
    ...tauri("microphone"),
    "src-tauri/icons/tray-on.png": () => png("live", 32),
    "src-tauri/icons/tray-off.png": () => png("muted", 32),
    "src-tauri/icons/tray-none.png": () => png("none", 32),
  }],
  battery: ["Toolkits/Battery", tauri("battery")],
  multidesk: ["Toolkits/Multi-Desk", tauri("multidesk")],
  calendar: ["Toolkits/Calendar", tauri("calendar")],
  killterminal: ["Toolkits/KillTerminal", tauri("killterminal")],
  cast: ["Toolkits/CastNoah", { "crates/host/assets/icon.ico": () => ico("cast"), "crates/host/assets/icon.png": () => png("cast", 128), "crates/host/assets/moai.png": () => statue("cast", 128),
    "crates/android/res/drawable-nodpi/moai.png": () => statue("cast", 384), "crates/android/res/drawable-nodpi/front.png": () => inCircle("cast", 432) }],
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
