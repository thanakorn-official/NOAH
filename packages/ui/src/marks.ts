/** The logo of each program: a stone tile in its colour with one sign on it, for its icon, its window and its
 *  download. No moai: that is NOAH's own logo and, in NOAH, the statue that stands for the program.
 *  `pnpm icons` in NOAH's repository makes the icon files from it. */

import { drawMoai } from "./moai.ts";

const INK = "#252327";
const WHITE = "#fdfcfd";

const fill = (colour: string, d: string) => `<path fill="${colour}" d="${d}"/>`;
const box = (x: number, y: number, w: number, h: number, r: number, colour: string) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${colour}"/>`;
const dot = (x: number, y: number, r: number, colour: string) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${colour}"/>`;
const line = (d: string, colour: string, width: number) => `<path d="${d}" fill="none" stroke="${colour}" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round"/>`;

const POINTER = "M360 330L694 566L548 590L628 726L556 768L476 630L374 738Z";

/** `lit` and `shade` are the two sides of the stone, `sign` is drawn on 1024 square. */
interface Mark { lit: string; shade: string; sign: string }

const microphone = (more = "") => box(392, 206, 240, 400, 120, WHITE)
  + line("M286 500A226 226 0 0 0 738 500M512 730V826M404 826H620", WHITE, 62) + more;

const MARKS = {
  // One request, split among several.
  workspace: { lit: "#f7b52e", shade: "#e59a17", sign: line("M512 400V640M288 640V520H736V640", INK, 46) + box(400, 200, 224, 224, 62, INK) + box(188, 610, 200, 200, 56, INK) + box(412, 610, 200, 200, 56, WHITE) + box(636, 610, 200, 200, 56, INK) },
  chat: { lit: "#4a7df0", shade: "#3464d4", sign: fill(WHITE, "M306 236H718A108 108 0 0 1 826 344V584A108 108 0 0 1 718 692H520L352 822A20 20 0 0 1 320 806V692H306A108 108 0 0 1 198 584V344A108 108 0 0 1 306 236Z") + dot(356, 464, 46, "#3464d4") + dot(512, 464, 46, "#3464d4") + dot(668, 464, 46, "#3464d4") },
  deck: { lit: "#7464cf", shade: "#5b4cb4", sign: box(212, 212, 276, 276, 74, WHITE) + box(536, 212, 276, 276, 74, "#ffcf4d") + box(212, 536, 276, 276, 74, WHITE) + box(536, 536, 276, 276, 74, WHITE) },
  keeptang: { lit: "#1c9c84", shade: "#14806c", sign: box(196, 330, 632, 464, 92, WHITE) + line("M284 268H660", WHITE, 72) + `<path d="M828 470H682A92 92 0 0 0 682 654H828Z" fill="#ffcf4d"/>` + dot(692, 562, 32, "#14806c") },
  microphone: { lit: "#f0604a", shade: "#d5472f", sign: microphone() },
  live: { lit: "#38a56c", shade: "#26834f", sign: microphone() },
  muted: { lit: "#d5472f", shade: "#b0341f", sign: microphone(line("M250 212L774 812", "#b0341f", 150) + line("M250 212L774 812", WHITE, 62)) },
  /** No microphone to switch. */
  none: { lit: "#8c868d", shade: "#736d75", sign: microphone() },
  cast: { lit: "#22aebf", shade: "#148c9c", sign: line("M250 420V330A76 76 0 0 1 326 254H700A76 76 0 0 1 776 330V694A76 76 0 0 1 700 770H606", WHITE, 74) + dot(268, 756, 56, WHITE) + line("M250 582A192 192 0 0 1 442 774", WHITE, 74) },
  multidesk: { lit: "#4a9df0", shade: "#2f7dd0", sign: box(176, 226, 440, 330, 66, WHITE) + box(408, 468, 440, 330, 66, "#2f7dd0") + box(436, 496, 412, 302, 56, "#ffcf4d") + line(POINTER, WHITE, 52) + fill(INK, POINTER) },
  killterminal: { lit: "#4c4852", shade: "#37333c", sign: line("M250 320L432 512L250 704", "#7be0a4", 84) + line("M572 420L772 620M772 420L572 620", "#ff6d5c", 84) },
  calendar: { lit: "#e2574c", shade: "#c63f36", sign: box(208, 252, 608, 566, 92, WHITE) + fill("#ffd9d4", "M208 420V344A92 92 0 0 1 300 252H724A92 92 0 0 1 816 344V420Z") + line("M364 196V304M660 196V304", WHITE, 66) + box(306, 496, 116, 100, 30, "#c9c3c9") + box(454, 496, 116, 100, 30, "#c9c3c9") + box(602, 496, 116, 100, 30, "#c9c3c9") + box(306, 642, 116, 100, 30, "#c9c3c9") + box(454, 642, 116, 100, 30, "#c63f36") },
  battery: { lit: "#34a869", shade: "#22854f", sign: line("M446 206H578", WHITE, 72) + box(306, 246, 412, 580, 104, WHITE) + fill("#22854f", "M560 326L392 566H498L464 746L632 506H526Z") },
} as const satisfies Record<string, Mark>;
/** NOAH's own logo is its moai. */
export type MarkName = keyof typeof MARKS | "noah";
export const MARK_NAMES = [...Object.keys(MARKS), "noah"] as MarkName[];

/** The tile, whose lit side meets the shade along a slanted edge like the planes of the stone heads. */
const TILE = `<rect x="64" y="64" width="896" height="896" rx="212"/>`;

/** One logo as SVG, 1024 square. `full` fills the square to its edges, for systems that cut the shape themselves. */
export function drawMark(name: MarkName, { full = false }: { full?: boolean } = {}): string {
  if (name === "noah") return drawMoai("noah");
  const { lit, shade, sign }: Mark = MARKS[name];
  const ground = fill(lit, "M0 0H1024V1024H0Z") + fill(shade, "M0 0H420L300 1024H0Z");
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">${full ? ground : `<clipPath id="t">${TILE}</clipPath><g clip-path="url(#t)">${ground}</g>`}${sign}</svg>`;
}
