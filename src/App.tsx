/** The window: the programs on their island, the AI providers, the money and who made it all, and a panel beside them. */
import { Ask, Button, IconButton, Moai, Panel, Problem as Wrong } from "@noah/ui";
import { CloudOff, Download, RefreshCw, Settings as Gear } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { AboutPage } from "./AboutPage";
import { api, onOverview, onSelfUpdate, type Overview, type Problem, type Program, type SelfUpdate } from "./api";
import { BatchPanel } from "./BatchPanel";
import { problemText, translator, type Key, type Language } from "./i18n";
import { GuidePanel } from "./GuidePanel";
import { HandsPage, useHands } from "./HandsPage";
import { HistoryPanel } from "./HistoryPanel";
import { Island, statusText } from "./Island";
import { outdated, type Action } from "./model";
import { AskPanel, MoneyPage, useMoney } from "./MoneyPage";
import { ProgramPanel } from "./ProgramPanel";
import { ProvidersPage } from "./ProvidersPage";
import { SettingsPanel } from "./SettingsPanel";

type Page = "programs" | "ai" | "hands" | "money" | "about";
const PAGES: ReadonlyArray<readonly [Page, Key]> = [["programs", "page.programs"], ["ai", "page.ai"], ["hands", "page.hands"], ["money", "money.title"], ["about", "page.about"]];

export function App() {
  const [overview, setOverview] = useState<Overview | null>(null);
  const [failed, setFailed] = useState(false);
  const [self, setSelf] = useState<SelfUpdate>({ step: "idle" });
  const [page, setPage] = useState<Page>("programs");
  const [settings, setSettings] = useState(false);
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const [problem, setProblem] = useState<{ id: string; problem: Problem } | null>(null);

  const [asking, setAsking] = useState(false);
  const [notUpdated, setNotUpdated] = useState<string | null>(null);
  const [notDone, setNotDone] = useState<string | null>(null);

  const money = useMoney(page === "money");
  const { hands, load: loadHands } = useHands(page === "hands");

  const load = useCallback(() => {
    api.overview().then((next) => { setOverview(next); setFailed(false); }, () => setFailed(true));
  }, []);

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

  const language: Language = overview?.settings.language ?? "th";
  const theme = overview?.settings.theme ?? "auto";
  useEffect(() => {
    document.documentElement.lang = language;
    document.documentElement.dataset.theme = theme;
  }, [language, theme]);

  const t = translator(language);
  if (!overview) return failed ? <p className="fatal" role="alert">{t("loadFailed")}</p> : null;

  /** Runs a command for a program and keeps what went wrong beside it. */
  const run = (id: string, work: Promise<void>) => {
    setProblem(null);
    void work.catch((error: Problem) => setProblem({ id, problem: error })).finally(load);
  };

  /** The same for several programs. */
  const runMany = (work: Promise<string[] | void>) => {
    setNotDone(null);
    void work.then(
      (failed) => { if (failed && failed.length > 0) setNotDone(t("batch.failed", { names: failed.join(", ") })); },
      (error: Problem) => setNotDone(problemText(language, error)),
    ).finally(load);
  };
  const choose = (ids: ReadonlySet<string>) => {
    setChosen(ids);
    setNotDone(null);
    if (ids.size > 0) setSettings(false);
  };

  const { all, open } = outdated(overview.programs);
  const newer = self.step === "ready" || self.step === "available" ? 1 : 0;
  const working = overview.programs.some((item) => item.work);
  const names = open.map((item) => item.name).join(", ");
  const updateAll = (openToo: boolean) => {
    setAsking(false);
    setNotUpdated(null);
    void api.updateAll(openToo).then(
      (failed) => { if (failed.length > 0) setNotUpdated(t("updateFailed", { names: failed.join(", ") })); },
      (error: Problem) => setNotUpdated(problemText(language, error)),
    ).finally(load);
  };

  const picked = overview.programs.filter((item) => chosen.has(item.id));
  const program = picked.length === 1 ? picked[0] : undefined;
  const shown = program && (problem?.id === program.id ? problem.problem : program.problem);
  /** From the stone itself. What would close an open program, or needs the phone, is settled in the panel. */
  const act = (item: Program, action: Action) => {
    const asks = (action === "update" && item.running) || (action === "link" && item.android);
    if (asks || action === "install" || action === "update") choose(new Set([item.id]));
    if (asks) return;
    run(item.id, action === "open" ? api.open(item.id) : action === "link" ? api.openLink(item.id) : api.install(item.id));
  };
  const time = overview.checkedAt && new Date(overview.checkedAt).toLocaleTimeString(language, { hour: "2-digit", minute: "2-digit" });
  const offline = overview.programs.some((item) => item.problem === "offline");
  const go = (to: Page) => { setPage(to); setSettings(false); };
  const keepTang = overview.programs.find((item) => item.id === "keeptang");

  const side = settings ? (
    <SettingsPanel overview={overview} self={self} t={t} onChanged={load} onAbout={() => go("about")} />
  ) : page === "programs" && program ? (
    <ProgramPanel key={program.id} program={program} state={statusText(program, t)} problem={shown ? problemText(language, shown) : null} oneTray={overview.settings.oneTray} language={language} t={t} run={(work) => run(program.id, work)} onMoney={() => go("money")} />
  ) : page === "programs" && picked.length > 1 ? (
    <BatchPanel programs={picked} problem={notDone} oneTray={overview.settings.oneTray} busy={working} t={t} run={runMany} onDrop={(id) => choose(new Set([...chosen].filter((one) => one !== id)))} />
  ) : page === "programs" ? (
    <GuidePanel programs={overview.programs} language={language} onPick={(id) => choose(new Set([id]))} onAi={() => go("ai")} t={t} />
  ) : page === "hands" ? (
    <HistoryPanel language={language} t={t} />
  ) : page === "money" && money.report ? (
    <AskPanel money={money} t={t} onConnect={() => go("ai")} />
  ) : null;

  return (
    <div className="app" data-side={side ? "" : undefined}>
      <header className="top">
        <Moai of="noah" size={38} />
        <h1>NOAH</h1>
        <nav aria-label={t("pages")}>
          {PAGES.map(([to, name]) => <button key={to} type="button" aria-current={page === to ? "page" : undefined} onClick={() => go(to)}>{t(name)}</button>)}
        </nav>
        <span className="spacer" />
        {all.length > 0 ? (
          <Button kind="primary" icon={Download} disabled={working} aria-label={t("updateAll", { count: all.length + newer })} onClick={() => (open.length > 0 ? setAsking(true) : updateAll(true))}><span className="long">{t("updateAll", { count: all.length + newer })}</span><span className="short">{t("updateShort")} ({all.length + newer})</span></Button>
        ) : (self.step === "ready" || self.step === "available") && (
          <Button kind="primary" onClick={() => void api.installSelfUpdate()}>{t("updateSelf", { version: self.version })}</Button>
        )}
        <span className="checked" role="status">
          {offline && <CloudOff size={15} aria-hidden="true" />}
          {overview.checking ? t("checking") : time ? t("checkedAt", { time }) : t("neverChecked")}
        </span>
        <IconButton name={t("check")} icon={RefreshCw} turning={overview.checking} disabled={overview.checking} onClick={() => void api.check()} />
        <IconButton name={t("settings")} icon={Gear} aria-pressed={settings} onClick={() => setSettings(!settings)} />
      </header>
      <div className="notices">
        {asking && open.length > 0 && !working && (
          <Ask danger text={t("updateAllAsk", { names })} close={{ name: t("cancel"), run: () => setAsking(false) }}>
            {all.length > open.length && <Button onClick={() => updateAll(false)}>{t("updateClosed", { count: all.length - open.length })}</Button>}
            <Button kind="primary" onClick={() => updateAll(true)}>{t("updateAllYes")}</Button>
          </Ask>
        )}
        {notUpdated && <Wrong close={{ name: t("cancel"), run: () => setNotUpdated(null) }}>{notUpdated}</Wrong>}
      </div>
      {page === "programs" ? (
        <Island programs={overview.programs} chosen={settings ? new Set() : chosen} choose={choose} onDo={act} language={language} t={t} />
      ) : (
        <main>
          {page === "ai" ? <ProvidersPage language={language} t={t} />
            : page === "hands" ? <HandsPage hands={hands} load={loadHands} language={language} t={t} />
            : page === "about" ? <AboutPage version={overview.version} programs={overview.programs} language={language} t={t} />
            : <MoneyPage money={money} language={language} syncs={keepTang?.android === false} t={t} onKeepTang={keepTang?.installed ? () => run("keeptang", api.open("keeptang")) : null} />}
        </main>
      )}
      {side && <Panel edge="side">{side}</Panel>}
    </div>
  );
}
