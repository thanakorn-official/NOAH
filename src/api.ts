/** NOAH's own commands, with the shapes Rust answers in. The window has no other way out. */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Problem =
  | "offline" | "notReleased" | "badRelease" | "badSignature" | "disk"
  | "installFailed" | "uninstallFailed" | "notInstalled" | "openFailed" | "busy"
  | "inUse" | "signOutFailed" | "noWinget" | "badKey" | "badAddress" | "noAnswer" | "notAnApi" | "notKeepTang" | "helperFailed";

export type Work =
  | { step: "waiting" }
  | { step: "downloading"; percent: number }
  | { step: "installing" }
  | { step: "uninstalling" };

export interface Release { version: string; notes: string; url: string; manual: boolean }

export interface Program {
  id: string;
  section: "extensions" | "toolkits";
  name: string;
  summary: { th: string; en: string };
  /** What it is for, in a few words. */
  short: { th: string; en: string };
  /** There is an APK to get with the phone. */
  phone: boolean;
  /** Nothing for this PC, only that APK. */
  android: boolean;
  soon: boolean;
  installed: string | null;
  running: boolean;
  latest: Release | null;
  update: boolean;
  autoUpdate: boolean;
  /** It has an icon beside the clock, and whether it keeps that when NOAH's stands for the others. */
  tray: boolean;
  ownTray: boolean;
  /** The name of the program that does its work now; it is only here until it is uninstalled. */
  movedTo: string | null;
  work: Work | null;
  problem: Problem | null;
}

export interface Settings {
  language: "th" | "en";
  theme: "auto" | "light" | "dark";
  keepRunning: boolean;
  updateNoah: boolean;
  /** NOAH's icon beside the clock stands for the programs too. */
  oneTray: boolean;
}

/** An open program that left its icon to NOAH, and what that icon would say. */
export interface Guest { id: string; name: string; said: string | null }

export interface Overview {
  programs: Program[];
  checking: boolean;
  checkedAt: number | null;
  settings: Settings;
  startWithWindows: boolean;
  version: string;
}

export type SelfUpdate =
  | { step: "idle" | "checking" | "upToDate" }
  | { step: "available" | "ready"; version: string; notes: string }
  | { step: "downloading"; version: string; percent: number }
  | { step: "failed"; reason: "offline" | "signature" | "install" };

export interface Limit {
  /** 300 for five hours, 10080 for a week. */
  minutes: number | null;
  scope: string | null;
  usedPercent: number;
  resetsAt: number | null;
}

/** The program's own account, which all else on this PC uses too, has no id. */
export interface CliAccount { id: string | null; name: string | null; active: boolean }

export interface Cli {
  id: string;
  name: string;
  maker: string;
  command: string;
  installed: boolean;
  version: string | null;
  hasAccount: boolean;
  /** Null when the program has no way to tell. */
  signedIn: boolean | null;
  plan: string | null;
  usage: { plan: string | null; limits: Limit[] } | null;
  needsNode: boolean;
  /** Empty when it can have only its own account. */
  accounts: CliAccount[];
  /** "window" when the program asks which account in a window of its own. */
  signOut: "here" | "window" | null;
  /** A console window is open in which the user signs in or out. */
  waiting: boolean;
  work: "installing" | "installingNode" | "uninstalling" | null;
  problem: Problem | null;
}

export interface Api { id: string; name: string; url: string; model: string | null; models: string[]; problem: Problem | null }

export interface Providers {
  looked: boolean;
  clis: Cli[];
  /** The first is the one programs get when they do not ask for another. */
  apis: Api[];
  presets: Array<{ id: string; name: string; url: string; keyPage: string | null }>;
}

/** Amounts are in satang, months are `2026-12`. */
export interface Report {
  /** When KeepTang wrote it. */
  at: number;
  month: string;
  months: Array<{ month: string; income: number; spent: number }>;
  unfinished: boolean;
  usualSpent: number | null;
  categories: Array<{ name: string; spent: number; usual: number | null }>;
  regular: Array<{ title: string; amount: number; day: number }>;
  regularSum: number;
  large: Array<{ title: string; category: string; amount: number; date: string }>;
}
export type Unanswered = { kind: "noProvider" } | { kind: "provider"; text: string };

export type Level = "off" | "folders" | "full";
export interface Rights { level: Level; folders: Array<{ path: string; edit: boolean }>; commands: boolean }
/** An AI, and whether it has NOAH's tools in all its accounts. */
export interface Helper { id: string; name: string; has: "all" | "some" | "none" }
export interface Pair {
  id: string;
  name: string | null;
  address: string | null;
  online: boolean;
  /** It was invited and has not come yet; until then its key is shown. */
  waiting: boolean;
  key: string | null;
}
export interface Hands { pc: string; rights: Rights; pairs: Pair[]; port: number | null; addresses: string[]; helpers: Helper[] }
/** Something done with a file. `result` is "done" or the code of a refusal. */
export interface Entry { id: string; at: number; who: string; pc: string; tool: string; path: string; to: string | null; result: string; can_undo: boolean }
export interface Refusal { code: string }
export type PairProblem = "badKey" | "badAddress" | "noAnswer" | "wrongKey" | "known" | "tooMany" | "disk" | "port";

export interface Qr { size: number; dots: boolean[] }

export const api = {
  overview: () => invoke<Overview>("overview"),
  check: () => invoke<void>("check_updates"),
  install: (id: string) => invoke<void>("install_program", { id }),
  /** Answers with the names of the programs that did not work. */
  updateAll: (openToo: boolean) => invoke<string[]>("update_all", { openToo }),
  uninstall: (id: string) => invoke<void>("uninstall_program", { id }),
  /** Installs or updates these, one after the other. Like its opposite it answers with the names that did not work. */
  installMany: (ids: string[]) => invoke<string[]>("install_programs", { ids }),
  uninstallMany: (ids: string[]) => invoke<string[]>("uninstall_programs", { ids }),
  open: (id: string) => invoke<void>("open_program", { id }),
  openLink: (id: string) => invoke<void>("open_link", { id }),
  qr: (id: string) => invoke<Qr>("link_qr", { id }),
  setAutoUpdate: (ids: string[], on: boolean) => invoke<void>("set_auto_update", { ids, on }),
  saveSettings: ({ language, theme, keepRunning, updateNoah, oneTray }: Settings) =>
    invoke<void>("save_settings", { language, theme, keepRunning, updateNoah, oneTray }),
  setOwnTray: (ids: string[], on: boolean) => invoke<void>("set_own_tray", { ids, on }),
  trayPrograms: () => invoke<Guest[]>("tray_programs"),
  /** Shows the card of that program, or closes the program. */
  trayTell: (id: string, quit: boolean) => invoke<void>("tray_tell", { id, quit }),
  trayWindow: () => invoke<void>("tray_window"),
  fitCard: (height: number, first: boolean) => void invoke("card_fit", { height, first }),
  closeCard: () => void invoke("card_close"),
  setStartWithWindows: (on: boolean) => invoke<void>("set_start_with_windows", { on }),
  selfUpdate: () => invoke<SelfUpdate>("self_update_state"),
  installSelfUpdate: () => invoke<void>("self_update_install"),
  providers: () => invoke<Providers>("providers"),
  lookForProviders: (fresh: boolean) => invoke<void>("look_for_providers", { fresh }),
  installCli: (id: string) => invoke<void>("install_cli", { id }),
  signInCli: (id: string) => invoke<void>("sign_in_cli", { id }),
  signOutCli: (id: string) => invoke<void>("sign_out_cli", { id }),
  uninstallCli: (id: string) => invoke<void>("uninstall_cli", { id }),
  addCliAccount: (id: string) => invoke<void>("add_cli_account", { id }),
  chooseCliAccount: (id: string, account: string | null) => invoke<void>("choose_cli_account", { id, account }),
  removeCliAccount: (id: string, account: string) => invoke<void>("remove_cli_account", { id, account }),
  connectApi: (to: { preset: string | null; name: string; url: string; key: string }) => invoke<void>("connect_api", to),
  chooseApiModel: (id: string, model: string) => invoke<void>("choose_api_model", { id, model }),
  preferApi: (id: string) => invoke<void>("prefer_api", { id }),
  disconnectApi: (id: string) => invoke<void>("disconnect_api", { id }),
  moneyReport: (month: string | null) => invoke<Report | null>("money_report", { month }),
  moneyImport: (text: string) => invoke<void>("money_import", { text }),
  moneyForget: () => invoke<void>("money_forget"),
  /** Id and name of what can be asked, the default first. */
  moneyAdvisers: () => invoke<Array<[string, string]>>("money_advisers"),
  moneyAsk: (month: string, question: string, adviser: string) => invoke<string>("money_ask", { month, question, adviser }),
  hands: () => invoke<Hands>("hands"),
  handsHistory: () => invoke<Entry[]>("hands_history"),
  /** Answers with the real names of the folders, or refuses with a `Refusal`. */
  handsAllow: (rights: Rights) => invoke<Rights>("hands_allow", { rights }),
  handsPick: () => invoke<string | null>("hands_pick"),
  handsUndo: (id: string, force: boolean) => invoke<void>("hands_undo", { id, force }),
  pairInvite: () => invoke<string>("pair_invite"),
  pairJoin: (address: string, key: string) => invoke<string>("pair_join", { address, key }),
  pairRemove: (id: string) => invoke<void>("pair_remove", { id }),
  setHelper: (id: string, on: boolean) => invoke<void>("helper_set", { id, on }),
  openKeyPage: (id: string) => invoke<void>("open_key_page", { id }),
};

export const onOverview = (run: () => void) => listen("noah://overview", run);
export const onProviders = (run: () => void) => listen("noah://providers", run);
export const onHands = (run: () => void) => listen("noah://hands", run);
export const onMoney = (run: () => void) => listen("noah://money", run);
export const onSelfUpdate = (run: (state: SelfUpdate) => void) =>
  listen<SelfUpdate>("noah://self-update", (event) => run(event.payload));
