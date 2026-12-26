/** The moai of NOAH, and what each does in its program: the statues in the windows. All of it is drawn here,
 *  without a background. A program's own logo, which has no moai, is in marks.ts. */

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
const headEdge = "M500 200C620 200 690 230 715 270C745 310 780 370 782 390C780 430 765 460 757 480C790 510 850 580 858 605C860 630 840 660 828 688C845 720 865 750 869 780C868 795 862 800 860 805C870 850 900 930 900 955C898 975 880 985 870 988L772 1020L783 1073";
const bodyEdge = "C850 1090 890 1120 920 1160C940 1190 957 1215 957 1230C955 1243 945 1248 935 1248H180C155 1248 142 1225 143 1200C150 1130 180 1060 225 1010C250 985 290 970 328 963";
const headBack = "L331 955C290 925 250 900 250 880C255 800 270 730 274 672C240 650 215 625 213 600C215 530 220 450 240 390C270 290 370 200 500 200Z";
const outline = headEdge + bodyEdge + headBack;

const fill = (colour: string, d: string) => `<path fill="${colour}" d="${d}"/>`;

export type Tone = "stone" | "live" | "cut";
/** From the cap to the arm. Green and red are for a battery that charges or runs low. */
const TONES: Record<Tone, readonly string[]> = {
  stone: ["#8c8689", "#b9b1b2", "#777178", "#aaa3a6", "#bcb5b7", "#7d777e", "#77717a", "#969197", "#736d75"],
  live: ["#3d9a68", "#7fd0a2", "#2c7f53", "#5bb886", "#86d6a9", "#328a5b", "#2c7f53", "#48a876", "#29764d"],
  cut: ["#c0503f", "#ef9a8b", "#9c3628", "#db705e", "#f0a092", "#a63c2d", "#9c3628", "#cb5c4a", "#913023"],
};
const HEAD = [cap, capLit, side, face, nose, noseShade];
const BODY = [neck, chest, arm];
const painted = (parts: readonly string[], colours: readonly string[]) => parts.map((part, i) => fill(colours[i] ?? INK, part)).join("");

/** From the side. `nod` turns the head on the neck, in degrees: 0 looks up at the sky, 16 straight ahead, more
 *  looks down. `left` faces the other way, and the light still comes from the right. */
function sideOn(tone: Tone, { nod = 0, left = false, onFace = "" }: { nod?: number; left?: boolean; onFace?: string } = {}): string {
  const [a, b, c, d, e, f, g, h, i] = TONES[tone] as [string, string, string, string, string, string, string, string, string];
  const head = left ? [b, a, d, c, f, e] : [a, b, c, d, e, f];
  const body = left ? [g, i, h] : [g, h, i];
  const whole = nod === 0
    ? fill(INK, outline) + painted(HEAD, head) + painted(BODY, body) + onFace
    : fill(INK, `M783 1073${bodyEdge}L420 860L700 900Z`) + painted(BODY, body)
      + `<g transform="rotate(${nod} 560 930)">${fill(INK, headEdge + headBack)}${painted(HEAD, head)}${onFace}</g>`;
  return left ? `<g transform="translate(1100 0) scale(-1 1)">${whole}</g>` : whole;
}

type Eyes = "shade" | "shut" | "stern" | readonly [x: number, y: number];
/** From the front, as those of Ahu Tongariki stand. `eyes`: only the shade under the brow, shut, stern, or the
 *  white coral eyes some of them had, looking to where the numbers say (-1 to 1). */
function headOn(tone: Tone, { eyes = "shade", smile = false, turn = 0, hat = "" }: { eyes?: Eyes; smile?: boolean; turn?: number; hat?: string } = {}): string {
  const [mid, light, dark, lit, bright, shade, , plain, deep] = TONES[tone] as [string, string, string, string, string, string, string, string, string];
  const shoulders = "M171 1222C176 1120 236 1052 372 1012H728C864 1052 924 1120 929 1222Z";
  const ears = "M338 452L286 470L268 806L300 838L352 820ZM762 452L814 470L832 806L800 838L748 820Z";
  const skull = "M384 262C430 226 670 226 716 262C748 320 770 400 774 470L764 640L752 868L668 962H432L348 868L336 640L326 470C330 400 352 320 384 262Z";
  const socket = "M352 488H748L738 566L620 588L596 520H504L480 588L362 566Z";
  const eye = (x: number) => {
    if (eyes === "shade") return "";
    if (eyes === "shut") return fill(x < 550 ? dark : lit, `M${x - 66} 500H${x + 66}L${x + 58} 562Q${x} 584 ${x - 58} 562Z`) + line(`M${x - 50} 556Q${x} 584 ${x + 50} 556`, INK, 16);
    const [dx, dy] = eyes === "stern" ? [0, 0.4] : eyes;
    return `<ellipse cx="${x}" cy="536" rx="56" ry="${eyes === "stern" ? 25 : 34}" fill="#f8f5f2"/><circle cx="${x + dx * 28}" cy="${538 + dy * 11}" r="${eyes === "stern" ? 19 : 23}" fill="${INK}"/>`
      + (eyes === "stern" ? fill(x < 550 ? mid : light, x < 550 ? `M${x - 78} 478H${x + 76}V538Z` : `M${x + 78} 478H${x - 76}V538Z`) : "");
  };
  const head = edged(`<path d="${ears}" fill="${dark}"/>`) + fill(shade, "M762 452L814 470L832 806L800 838L748 820Z")
    + edged(`<path d="${skull}" fill="${lit}"/>`)
    // The left lies in the shade, down to the chin.
    + fill(dark, "M326 470L336 640L348 868L432 962H506L476 800L488 560L470 470Z")
    + fill(mid, "M384 262C402 247 452 238 506 236L484 488H326C330 400 352 320 384 262Z") + fill(light, "M506 236C600 232 694 242 716 262C748 320 770 400 774 488H484Z")
    + fill(INK, socket) + eye(424) + eye(676)
    + fill(shade, "M512 470H552L548 742L450 726L456 668Z") + fill(bright, "M552 470H588L644 668L650 726L548 742Z")
    + fill(INK, "M450 726L548 742L650 726L632 764L548 778L468 764Z")
    + line(smile ? "M446 832Q550 882 654 832" : "M452 850Q550 822 648 850", INK, 24) + fill(light, smile ? "M490 896Q550 908 612 896L598 918H504Z" : "M480 884Q550 868 622 884L604 908H498Z");
  return edged(`<path d="${shoulders}" fill="${plain}"/>`) + fill(deep, "M171 1222C176 1120 236 1052 372 1012H470L430 1222Z") + fill(INK, "M372 1012H728L650 1050H450Z")
    + `<g transform="rotate(${turn} 550 980)">${head}${hat}</g>`;
}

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
/** The red stone some wear on the head. */
const pukao = () => `<g transform="translate(550 196)">${edged(`<path d="M-158-140H158L172 62Q0 100-172 62Z" fill="#b4573f"/>`, fill("#8f3f2b", "M-158-140H-20L-34 84Q-110 78-172 62Z") + fill("#cf7052", "M-20-140H158L160-112H-22Z"))}</g>`;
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

interface Pose { figure: (tone: Tone, near: boolean) => string; thing?: () => string; at?: Spot; near?: Spot; moai?: Spot; nearMoai?: Spot }
/** How each stands and what it holds. The `near` spots are for 32 pixels and less: more of the head and of
 *  the thing, and no shoulders. */
const POSES = {
  noah: { figure: (tone) => sideOn(tone), moai: [-4, -165, 0.94], nearMoai: [-4, -165, 0.94] },
  microphone: { figure: (tone) => sideOn(tone, { nod: 13 }), thing: microphone, at: [856, 690, 0.98, 18], near: [800, 560, 1.35, 14] },
  live: { figure: (tone) => sideOn(tone, { nod: 13 }), thing: live, at: [856, 690, 0.98, 18], near: [800, 560, 1.35, 14] },
  muted: { figure: (tone, near) => sideOn(tone, { nod: 13, onFace: near ? "" : tape }), thing: silent, at: [846, 740, 0.88, 18], near: [752, 560, 1.3, 14] },
  chat: { figure: (tone) => sideOn(tone, { left: true, nod: 10 }), thing: bubble, at: [282, 806, 0.92], near: [380, 770, 1.3], moai: [70, -118, 0.9], nearMoai: [70, -165, 1] },
  deck: { figure: (tone) => headOn(tone, { eyes: [0, 1], smile: true }), thing: deck, at: [512, 850, 0.92, -4], near: [560, 760, 1.36], moai: [17, -118, 0.9], nearMoai: [-40, -165, 1] },
  workspace: { figure: (tone) => headOn(tone, { eyes: [0.35, 0], hat: `<g transform="translate(548 300) rotate(-3) scale(0.86)">${helmet()}</g>` }), moai: [17, -18, 0.82], nearMoai: [-40, 0, 1] },
  keeptang: { figure: (tone) => headOn(tone, { eyes: [1, 0.6], smile: true, turn: 4, hat: pukao() }), thing: coin, at: [800, 806, 0.92], near: [710, 720, 1.4], moai: [-22, 6, 0.8], nearMoai: [-110, 0, 0.96] },
  cast: { figure: (tone) => sideOn(tone, { left: true, nod: 22 }), thing: phone, at: [214, 770, 0.96, -10], near: [330, 640, 1.4, -6], moai: [100, -118, 0.9], nearMoai: [90, -165, 1] },
  killterminal: { figure: (tone) => headOn(tone, { eyes: "stern" }), thing: terminal, at: [742, 826, 0.86], near: [640, 720, 1.3], moai: [-66, -118, 0.9], nearMoai: [-130, -165, 1] },
  calendar: { figure: (tone) => sideOn(tone, { nod: 23 }), thing: calendar, at: [808, 822, 0.86, 8], near: [690, 700, 1.4], moai: [-130, -118, 0.9] },
  multidesk: { figure: (tone) => headOn(tone, { eyes: [1, 0], turn: -3 }), thing: screens, at: [760, 800, 0.82], near: [640, 690, 1.3], moai: [-70, -118, 0.9], nearMoai: [-130, -165, 1] },
  battery: { figure: (tone) => headOn(tone, { eyes: "shut", smile: true, turn: -6 }), thing: battery, at: [806, 790, 0.92, 8], near: [750, 650, 1.4, 6], moai: [-66, -118, 0.9], nearMoai: [-130, -165, 1] },
} as const satisfies Record<string, Pose>;
export type MoaiName = keyof typeof POSES;
export const MOAIS = Object.keys(POSES) as MoaiName[];

/** One picture as SVG, 1024 square. */
export function drawMoai(name: MoaiName, { near = false, tone = "stone" }: { near?: boolean; tone?: Tone } = {}): string {
  const pose: Pose = POSES[name];
  ids = 0;
  const stand = near ? pose.nearMoai ?? [-150, -165, 1] : pose.moai ?? [-104, -118, 0.9];
  const spot = near ? pose.near : pose.at;
  const figure = place(stand, pose.figure(tone, near));
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">${figure}${pose.thing && spot ? place(spot, pose.thing()) : ""}</svg>`;
}
