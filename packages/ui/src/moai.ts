/** The moai of NOAH, and what it does in each program: the logos and the statues in the windows. All of it
 *  is drawn here, without a background. `pnpm icons` in NOAH's repository makes the icon files from it. */

const INK = "#252327";
/** Around everything, so that the figure stands on any background. */
const EDGE = 28;

const cap = "M454 232C340 252 250 370 241 585L330 544L340 500L371 440C420 385 465 345 491 338Z";
const capLit = "M454 232C560 220 640 236 685 268C712 292 735 345 751 375C690 336 590 322 491 338Z";
const side = "M371 440L381 441L448 558L529 883C460 870 380 868 309 873L340 500Z";
const face = "M381 441L577 460L611 597C588 625 588 655 590 673C592 681 597 680 612 680C690 677 760 684 817 697L837 744C760 718 655 722 609 767C680 744 790 744 840 783L879 952L529 883L448 558Z";
const nose = "M637 405C650 399 675 398 686 403L834 590C750 578 680 592 607 648C605 630 607 612 611 597L719 544Z";
const noseShade = "M637 405L719 544L611 597L577 460C600 430 620 412 637 405Z";
const neck = "M417 904C540 945 640 1010 707 1090L370 980Z";
const chest = "M293 996C320 982 345 978 370 980L707 1090C770 1110 830 1125 860 1145C885 1165 905 1195 917 1222H470L431 1077C390 1045 340 1015 293 996Z";
const arm = "M293 996C220 1040 180 1130 171 1222H470L431 1077C390 1045 340 1015 293 996Z";
const headOutline = "M500 200C620 200 690 230 715 270C745 310 780 370 782 390C780 430 765 460 757 480C790 510 850 580 858 605C860 630 840 660 828 688C845 720 865 750 869 780C868 795 862 800 860 805C870 850 900 930 900 955C898 975 880 985 870 988L772 1020L783 1073";
const outline = `${headOutline}C850 1090 890 1120 920 1160C940 1190 957 1215 957 1230C955 1243 945 1248 935 1248H180C155 1248 142 1225 143 1200C150 1130 180 1060 225 1010C250 985 290 970 328 963L331 955C290 925 250 900 250 880C255 800 270 730 274 672C240 650 215 625 213 600C215 530 220 450 240 390C270 290 370 200 500 200Z`;

const fill = (colour: string, d: string) => `<path fill="${colour}" d="${d}"/>`;

export type Tone = "stone" | "live" | "cut";
/** From the cap to the arm. Green and red are for a battery that charges or runs low. */
const TONES: Record<Tone, readonly string[]> = {
  stone: ["#8c8689", "#b9b1b2", "#777178", "#aaa3a6", "#bcb5b7", "#7d777e", "#77717a", "#969197", "#736d75"],
  live: ["#3d9a68", "#7fd0a2", "#2c7f53", "#5bb886", "#86d6a9", "#328a5b", "#2c7f53", "#48a876", "#29764d"],
  cut: ["#c0503f", "#ef9a8b", "#9c3628", "#db705e", "#f0a092", "#a63c2d", "#9c3628", "#cb5c4a", "#913023"],
};
const PARTS = [cap, capLit, side, face, nose, noseShade, neck, chest, arm];
const moai = (tone: Tone) => fill(INK, outline) + PARTS.map((part, i) => fill(TONES[tone][i] ?? INK, part)).join("");

type Spot = readonly [x: number, y: number, scale: number, turn?: number];
const place = ([x, y, scale, turn = 0]: Spot, art: string) => `<g transform="translate(${x} ${y}) scale(${scale}) rotate(${turn})">${art}</g>`;
const box = (x: number, y: number, w: number, h: number, r: number, colour: string) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${colour}"/>`;
/** A thing with the same dark edge as the moai: `shape` is drawn again, wider, below itself. */
const edged = (shape: string, inside = "") => `<g stroke="${INK}" stroke-width="${EDGE * 2}" stroke-linejoin="round">${shape}</g>${shape}${inside}`;
let ids = 0;
/** Lit from the right like the moai: the left of `shape` lies in the shade, along a slanted edge. */
const shaded = (shape: string, x: number, height: number, colour: string) => {
  const id = `s${++ids}`;
  return `<clipPath id="${id}">${shape}</clipPath><g clip-path="url(#${id})">${fill(colour, `M-2000-2000H${x + 60}L${x - 60} ${height}V2000H-2000Z`)}</g>`;
};
const line = (d: string, colour: string, width: number) => `<path d="${d}" fill="none" stroke="${colour}" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round"/>`;

// Each thing is drawn around 0,0 and about 400 high.

function microphone(colour = "#f0604a", shade = "#c8432f", mesh = "#7c241a") {
  const handle = `<path d="M-58 40H58L38 330A38 38 0 0 1-38 330Z" fill="#4a464c"/>`;
  const head = `<rect x="-105" y="-190" width="210" height="230" rx="105" fill="${colour}"/>`;
  return edged(handle, shaded(handle, -4, 330, "#353238")) + edged(head, shaded(head, -20, 40, shade)
    + line("M-60-108H60M-72-58H72", mesh, 16)) + box(-92, 6, 184, 44, 18, "#d9d4d9");
}
const live = () => microphone("#45c480", "#2f9b61", "#1d5c3a");
/** Off: a grey microphone with a bar across. */
const silent = () => microphone("#a7a0a6", "#857e85", "#5d5960") + line("M-118 32L104-196", INK, 100) + line("M-118 32L104-196", "#ec4f3c", 48);
/** What keeps a muted moai quiet, on its mouth. */
const tape = `<g transform="translate(728 742) rotate(14)">${edged(box(-150, -48, 300, 96, 16, "#ec4f3c"), line("M-96-22L-60 22M-60-22L-96 22M-18-22L18 22M18-22L-18 22M60-22L96 22M96-22L60 22", "#fff", 15))}</g>`;
function bubble() {
  const shape = `<path d="M-160-130H-130L-96-236L-10-130H160A70 70 0 0 1 230-60V80A70 70 0 0 1 160 150H-160A70 70 0 0 1-230 80V-60A70 70 0 0 1-160-130Z" fill="#4a7df0"/>`;
  return edged(shape, shaded(shape, -90, 130, "#3260cc") + [-110, 0, 110].map((x) => `<circle cx="${x}" cy="10" r="34" fill="#fff"/>`).join(""));
}
function deck() {
  const board = box(-220, -165, 440, 330, 60, "#5b4fa0");
  const colours = ["#f0604a", "#f6c544", "#3fbf82", "#4a9df0", "#f4f1f4", "#ef86c0"];
  return edged(board, shaded(board, -60, 165, "#473c84")
    + colours.map((colour, i) => box(-172 + (i % 3) * 122, -120 + Math.floor(i / 3) * 124, 100, 100, 26, colour)).join(""));
}
function helmet() {
  const dome = `<path d="M-300 60C-300-150-170-250 10-250C190-250 292-130 300 40Z" fill="#f7b52e"/>`;
  const brim = `<path d="M-318 40H350A38 38 0 0 1 350 116H-318A38 38 0 0 1-318 40Z" fill="#ffd061"/>`;
  return edged(dome, shaded(dome, -70, 60, "#d88f14") + line("M20-236V0", "#ffd970", 60)) + edged(brim);
}
function coin() {
  const disc = `<circle r="190" fill="#f7bf3a"/>`;
  return edged(disc, shaded(disc, -40, 190, "#dc9a1b") + `<circle r="136" fill="none" stroke="#a86a0c" stroke-width="20"/>`
    + line("M-34-72V72M-34-72H16A36 36 0 0 1 16 0H-34M-34 0H26A36 36 0 0 1 26 72H-34M-4-104V104", "#6d4406", 30));
}
function phone() {
  const body = box(-125, -215, 250, 430, 52, "#4a464c");
  return edged(body, box(-97, -185, 194, 370, 30, "#26b3c4") + shadedBox(-97, -185, 194, 370, 30, "#178896")
    + `<circle cx="-52" cy="108" r="24" fill="#fff"/>` + line("M-52 30A78 78 0 0 1 26 108M-52-46A154 154 0 0 1 78 40", "#fff", 30));
}
const shadedBox = (x: number, y: number, w: number, h: number, r: number, colour: string) => shaded(box(x, y, w, h, r, colour), -20, y + h, colour);
function terminal() {
  const window = box(-230, -165, 460, 330, 54, "#34313a");
  const badge = `<circle cx="180" cy="120" r="104" fill="#ec4f3c"/>`;
  return edged(window, `<path d="M-230-85V-111A54 54 0 0 1-176-165H176A54 54 0 0 1 230-111V-85Z" fill="#8c8689"/>` + line("M-160-20L-95 35L-160 90M-50 95H20", "#7be0a4", 34))
    + edged(badge, line("M140 80L220 160M220 80L140 160", "#fff", 34));
}
function calendar() {
  const sheet = box(-190, -180, 380, 370, 54, "#faf8fa");
  const day = (x: number, y: number, colour = "#b9b1b8") => box(x, y, 66, 58, 16, colour);
  return edged(sheet, `<path d="M-190-62V-126A54 54 0 0 1-136-180H136A54 54 0 0 1 190-126V-62Z" fill="#e2574c"/>`
    + [-140, -33, 74].map((x) => day(x, -18) + day(x, 82, x === 74 ? "#2b57d6" : undefined)).join(""))
    + line("M-92-228V-150M92-228V-150", INK, 46);
}
/** Two screens, and the pointer on its way from one to the other. */
function screens() {
  const screen = (x: number, y: number, light: string, dark: string) => {
    const foot = box(x - 62, y + 118, 124, 66, 16, "#d9d4d9");
    const frame = box(x - 175, y - 125, 350, 250, 42, "#4a464c");
    return edged(foot) + edged(frame, box(x - 145, y - 95, 290, 190, 20, light) + shaded(box(x - 145, y - 95, 290, 190, 20, light), x - 20, y + 95, dark));
  };
  const pointer = `<path d="M-62-104L84 26L18 34L56 116L12 136L-26 54L-72 98Z" fill="#fff"/>`;
  return screen(-118, -92, "#4a9df0", "#3179c8") + screen(118, 84, "#f7b52e", "#d88f14") + `<g transform="translate(22 6)">${edged(pointer)}</g>`;
}
function battery() {
  const pole = box(-56, -248, 112, 80, 26, "#d9d4d9");
  const body = box(-125, -190, 250, 410, 58, "#4a464c");
  return edged(pole) + edged(body, box(-90, -152, 180, 334, 30, "#2d2a30") + box(-90, -60, 180, 242, 30, "#45c480") + shadedBox(-90, -60, 180, 242, 30, "#2f9b61")
    + fill("#fff", "M22-34L-46 76H-6L-22 160L50 42H8Z"));
}

interface Pose { thing?: () => string; at?: Spot; near?: Spot; moai?: Spot; nearMoai?: Spot; onFace?: string }
/** Where the moai and its thing stand. The `near` ones are for 32 pixels and less: more of the head and of
 *  the thing, and no shoulders. */
const POSES = {
  noah: { moai: [-4, -165, 0.94], nearMoai: [-4, -165, 0.94] },
  microphone: { thing: microphone, at: [842, 632, 1.02, 18], near: [800, 560, 1.35, 14] },
  live: { thing: live, at: [842, 632, 1.02, 18], near: [800, 560, 1.35, 14] },
  muted: { thing: silent, at: [812, 712, 0.96, 18], near: [752, 560, 1.3, 14], onFace: tape },
  chat: { thing: bubble, at: [758, 812, 0.98], near: [690, 770, 1.3] },
  deck: { thing: deck, at: [700, 800, 1.02, -6], near: [650, 740, 1.42] },
  workspace: { thing: helmet, at: [516, 214, 0.7, -5], near: [496, 254, 0.9, -5], moai: [120, 36, 0.78], nearMoai: [52, 56, 0.9] },
  keeptang: { thing: coin, at: [745, 772, 1.08], near: [690, 690, 1.5] },
  cast: { thing: phone, at: [775, 720, 1.05, 8], near: [735, 610, 1.45, 6] },
  killterminal: { thing: terminal, at: [702, 750, 1], near: [625, 690, 1.36] },
  calendar: { thing: calendar, at: [735, 765, 1.02, 6], near: [670, 660, 1.5] },
  multidesk: { thing: screens, at: [690, 770, 0.98], near: [625, 660, 1.36] },
  battery: { thing: battery, at: [785, 735, 1.02, 8], near: [745, 620, 1.45, 6] },
} as const satisfies Record<string, Pose>;
export type MoaiName = keyof typeof POSES;
export const MOAIS = Object.keys(POSES) as MoaiName[];

/** One picture as SVG, 1024 square. */
export function drawMoai(name: MoaiName, { near = false, tone = "stone" }: { near?: boolean; tone?: Tone } = {}): string {
  const pose: Pose = POSES[name];
  ids = 0;
  const stand = near ? pose.nearMoai ?? [-150, -165, 1] : pose.moai ?? [-104, -118, 0.9];
  const spot = near ? pose.near : pose.at;
  const held = pose.thing && spot ? place(spot, pose.thing()) : "";
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">${place(stand, moai(tone) + (near ? "" : pose.onFace ?? ""))}${held}</svg>`;
}
