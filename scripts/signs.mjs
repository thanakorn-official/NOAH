// Writes packages/ui/src/signs.tsx: the signs on buttons, rows and menus, taken from Phosphor Icons (MIT).
//   node scripts/signs.mjs <folder of @phosphor-icons/core>   after `npm pack @phosphor-icons/core` and unpacking it
// Things are solid, like what the statues hold; arrows, ticks and other strokes are drawn bold.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const from = process.argv[2];
if (!from) throw new Error("Where is @phosphor-icons/core? See the first lines of this file.");

/** What is called otherwise there. */
const NAMES = {
  Activity: "pulse", AlarmClock: "alarm", Album: "vinyl-record", ArrowDownToLine: "arrow-line-down", Award: "certificate", Badge: "seal", Banknote: "money", BarChart3: "chart-bar", Battery: "battery-full",
  BatteryMedium: "battery-high", Beaker: "flask", Bike: "bicycle", Bitcoin: "currency-btc", Blend: "intersect", Blocks: "diamonds-four", Bot: "robot", Box: "cube", Boxes: "package", Braces: "brackets-curly", Brackets: "brackets-square",
  Brush: "paint-brush", Building2: "building-office", Cable: "plugs-connected", Calendar: "calendar-dots", Cast: "screencast", Castle: "castle-turret", ChartColumn: "chart-bar", Cherry: "cherries", ChevronDown: "caret-down", ChevronLeft: "caret-left",
  ChevronRight: "caret-right", ChevronUp: "caret-up", ChevronsUpDown: "caret-up-down", CircleCheck: "check-circle", CircleHelp: "question", CircleX: "x-circle", Citrus: "orange", ClipboardCheck: "check-square-offset", ClipboardList: "clipboard-text",
  CloudOff: "cloud-slash", Cog: "gear-six", Contact: "address-book", CornerDownRight: "arrow-elbow-down-right", Cuboid: "cube-transparent", Dices: "dice-five", Download: "download-simple", Drama: "mask-happy", Dumbbell: "barbell", Earth: "globe-hemisphere-east",
  Ellipsis: "dots-three", ExternalLink: "arrow-square-out", EyeOff: "eye-slash", FileCheck: "file-text", FileDiff: "plus-minus", FileInput: "file-arrow-down", FileSearch: "file-magnifying-glass", FileUp: "file-arrow-up", Filter: "funnel", FolderCheck: "folder-star",
  FolderGit2: "git-branch", FolderKanban: "kanban", Forklift: "crane", Fuel: "gas-pump", Gamepad2: "game-controller", Gem: "sketch-logo", GitCommitHorizontal: "git-commit", Glasses: "eyeglasses", Grape: "orange-slice", HandHelping: "hand-heart",
  History: "clock-counter-clockwise", Home: "house", Inbox: "tray", KeyRound: "key", Landmark: "bank", Languages: "translate", Laptop: "laptop", Layers: "stack", LayoutGrid: "squares-four", Library: "books", LifeBuoy: "lifebuoy", LineChart: "chart-line", Link2: "link-simple",
  ListMinus: "list-dashes", LogIn: "sign-in", LogOut: "sign-out", Mail: "envelope-simple", Map: "map-trifold", Maximize: "corners-out", Maximize2: "arrows-out-simple", MessageCircle: "chat-circle", MessageCircleQuestionMark: "chat-circle-dots",
  MessageSquarePlus: "chat-centered-dots", Mic: "microphone", MicOff: "microphone-slash", MonitorSmartphone: "devices", Mountain: "mountains", Music: "music-notes", Navigation: "navigation-arrow", OctagonAlert: "warning-octagon", Orbit: "planet", Parentheses: "brackets-round",
  PenLine: "pencil-simple-line", PenTool: "pen-nib", Pencil: "pencil-simple", Pickaxe: "wall", Plane: "airplane", Podcast: "broadcast", PowerOff: "plugs", Puzzle: "puzzle-piece", Radar: "target", Radiation: "radioactive", Rat: "paw-print", RefreshCw: "arrows-clockwise", Regex: "asterisk",
  RotateCcw: "arrow-counter-clockwise", RotateCw: "arrow-clockwise", Rows3: "rows", Satellite: "shooting-star", Save: "floppy-disk", Scale: "scales", School: "chalkboard-teacher", ScrollText: "scroll", Search: "magnifying-glass", SearchCheck: "magnifying-glass-plus",
  Send: "paper-plane-tilt", Server: "hard-drives", Settings: "gear-six", Settings2: "gear-six", Share2: "share-network", ShieldAlert: "shield-warning", Ship: "boat", Smartphone: "device-mobile", Smile: "smiley", Snail: "butterfly", Sparkles: "sparkle", Speaker: "speaker-hifi",
  SquareArrowOutUpRight: "arrow-square-out", SquareCode: "code-block", Squirrel: "acorn", SunMoon: "circle-half", Sunrise: "sun-horizon", Telescope: "binoculars", TerminalSquare: "terminal-window", Trash2: "trash", TrendingUp: "trend-up", TriangleAlert: "warning", Turtle: "fish-simple",
  Tv: "television-simple", Undo2: "arrow-u-up-left", Unlink: "link-break", Unplug: "plugs", Upload: "upload-simple", Variable: "function", Volume2: "speaker-high", VolumeX: "speaker-slash", Wand: "magic-wand", Wand2: "magic-wand", Webhook: "webhooks-logo", Wifi: "wifi-high", Workflow: "tree-structure", Zap: "lightning",
};
/** Strokes, where a solid shape would say less. */
const BOLD = new Set(`Activity ArrowDown ArrowDownToLine ArrowLeft ArrowUp ArrowRight Check ChevronDown ChevronLeft ChevronRight ChevronUp ChevronsUpDown Code CornerDownRight Download Ellipsis ExternalLink FileDiff GitCommit GitCommitHorizontal
  LineChart Link Link2 ListChecks ListMinus LogIn LogOut Maximize Maximize2 Minus Parentheses Pi Plus Radical RefreshCw Regex Repeat RotateCcw RotateCw Search SearchCheck Sigma SlidersHorizontal SquareArrowOutUpRight TrendingUp Undo2 Unlink Upload Variable Wifi X
  Braces Brackets Infinity Bluetooth Usb QrCode Keyboard`.split(/\s+/));
const WANTED = JSON.parse(readFileSync(join(root, "scripts/signs.json"), "utf8"));

const kebab = (name) => name.replace(/(?<=[a-z])(?=[A-Z0-9])/g, "-").toLowerCase();
const drawn = new Map();
const lines = [];
for (const name of WANTED) {
  const kind = BOLD.has(name) ? "bold" : "fill";
  const file = `${NAMES[name] ?? kebab(name)}-${kind}`;
  const svg = readFileSync(join(from, "assets", kind, `${file}.svg`), "utf8");
  const paths = [...svg.matchAll(/<path d="([^"]+)"\/>/g)].map(([, d]) => d);
  if (!paths.length || svg.replace(/<path d="[^"]+"\/>/g, "").includes("<path")) throw new Error(`${file}: drawn in another way`);
  const d = paths.join("");
  // Two names for one drawing share it.
  const first = drawn.get(d);
  lines.push(`export const ${name} = ${first ? first : `/*#__PURE__*/ sign("${d}")`};`);
  if (!first) drawn.set(d, name);
}
writeFileSync(join(root, "packages/ui/src/signs.tsx"), `/** The signs on buttons, rows and menus: Phosphor Icons, MIT, © 2023 Phosphor Icons. Made by scripts/signs.mjs; not to be edited.
 *  Things are solid, like what the statues hold; arrows and ticks are strokes. */
import type { ComponentType, SVGProps } from "react";

export interface SignProps extends Omit<SVGProps<SVGSVGElement>, "children" | "ref"> { size?: number | string | undefined }
export type Icon = ComponentType<SignProps>;

const sign = (d: string): Icon => function Sign({ size = 20, ...rest }: SignProps) {
  return <svg viewBox="0 0 256 256" width={size} height={size} fill="currentColor" aria-hidden="true" {...rest}><path d={d} /></svg>;
};

${lines.join("\n")}
`);
console.log(`${lines.length} signs`);
