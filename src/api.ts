/** NOAH's own commands, with the shapes Rust answers in. The window has no other way out. */
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Problem =
  | "offline" | "notReleased" | "badRelease" | "badSignature" | "disk"
  | "installFailed" | "uninstallFailed" | "notInstalled" | "openFailed" | "busy";

export type Work =
  | { step: "downloading"; percent: number }
  | { step: "installing" }
  | { step: "uninstalling" };

export interface Release { version: string; notes: string; url: string; manual: boolean }

export interface Program {
  id: string;
  section: "extensions" | "toolkits";
  name: string;
  summary: { th: string; en: string };
  android: boolean;
  soon: boolean;
  installed: string | null;
  running: boolean;
  latest: Release | null;
  update: boolean;
  autoUpdate: boolean;
  work: Work | null;
  problem: Problem | null;
}

export interface Settings {
  language: "th" | "en";
  theme: "auto" | "light" | "dark";
  keepRunning: boolean;
  updateNoah: boolean;
}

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

export interface Qr { size: number; dots: boolean[] }

export const api = {
  overview: () => invoke<Overview>("overview"),
  check: () => invoke<void>("check_updates"),
  install: (id: string) => invoke<void>("install_program", { id }),
  uninstall: (id: string) => invoke<void>("uninstall_program", { id }),
  open: (id: string) => invoke<void>("open_program", { id }),
  openLink: (id: string) => invoke<void>("open_link", { id }),
  qr: (id: string) => invoke<Qr>("link_qr", { id }),
  setAutoUpdate: (id: string, on: boolean) => invoke<void>("set_auto_update", { id, on }),
  saveSettings: ({ language, theme, keepRunning, updateNoah }: Settings) =>
    invoke<void>("save_settings", { language, theme, keepRunning, updateNoah }),
  setStartWithWindows: (on: boolean) => invoke<void>("set_start_with_windows", { on }),
  selfUpdate: () => invoke<SelfUpdate>("self_update_state"),
  installSelfUpdate: () => invoke<void>("self_update_install"),
};

export const onOverview = (run: () => void) => listen("noah://overview", run);
export const onSelfUpdate = (run: (state: SelfUpdate) => void) =>
  listen<SelfUpdate>("noah://self-update", (event) => run(event.payload));
