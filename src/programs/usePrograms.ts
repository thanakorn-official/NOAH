/** The programs as Rust knows them, kept fresh, and the orders the window gives about them. */
import type { Toast } from "@noah/ui";
import type { SelfUpdate } from "@noah/ui";
import { useCallback, useEffect, useRef, useState } from "react";
import { api, onOverview, onSelfUpdate, type Overview, type Problem, type Program } from "../api";
import { problemText, translator } from "../i18n";
import { news, type News } from "./model";

export interface Orders {
  /** For one program. What goes wrong stays beside it. */
  run: (program: Program, work: Promise<void>) => void;
  /** For several. The answer has the names of those it did not work for. */
  runMany: (work: Promise<string[] | void>) => void;
  /** Asks Rust again, after something was changed. */
  load: () => void;
}

export function usePrograms(say: (toast: Omit<Toast, "id">) => void) {
  const [overview, setOverview] = useState<Overview | null>(null);
  const [failed, setFailed] = useState(false);
  const [self, setSelf] = useState<SelfUpdate>({ step: "idle" });
  const [wrong, setWrong] = useState<{ id: string; problem: Problem } | null>(null);
  const begun = useRef(new Map<string, Program>());

  const load = useCallback(() => {
    api.overview().then((next) => {
      setOverview(next);
      setFailed(false);
      for (const item of news(begun.current, next.programs)) tell(item, next.settings.language);
    }, () => setFailed(true));
    function tell({ what, program: { id, name, installed, running } }: News, language: "th" | "en") {
      const t = translator(language);
      const open = what !== "uninstalled" && !running;
      say({ text: t(`done.${what}`, { name, version: installed ?? "" }), ...(open ? { action: { name: t("open"), run: () => void api.open(id).catch(() => undefined).finally(load) } } : {}) });
    }
  }, [say]);

  useEffect(() => {
    load();
    api.selfUpdate().then(setSelf, () => undefined);
    const stops = [onOverview(load), onSelfUpdate(setSelf)];
    // Programs open and close without telling NOAH.
    window.addEventListener("focus", load);
    const timer = window.setInterval(() => { if (document.hasFocus()) load(); }, 5_000);
    return () => {
      window.removeEventListener("focus", load);
      window.clearInterval(timer);
      for (const stop of stops) void stop.then((off) => off());
    };
  }, [load]);

  const language = overview?.settings.language ?? "th";
  const run = useCallback(({ id, name }: Program, work: Promise<void>) => {
    setWrong(null);
    void work.catch((problem: Problem) => {
      setWrong({ id, problem });
      say({ text: `${name}: ${problemText(language, problem)}`, tone: "danger" });
    }).finally(load);
  }, [language, load, say]);
  const runMany = useCallback((work: Promise<string[] | void>) => {
    void work.then(
      (left) => { if (left && left.length > 0) say({ text: translator(language)("batch.failed", { names: left.join(", ") }), tone: "danger" }); },
      (problem: Problem) => say({ text: problemText(language, problem), tone: "danger" }),
    ).finally(load);
  }, [language, load, say]);

  /** What the last order did not manage, or what Rust ran into by itself. */
  const problemOf = (program: Program) => (wrong?.id === program.id ? wrong.problem : program.problem);
  return { overview, failed, self, orders: { run, runMany, load }, problemOf };
}
