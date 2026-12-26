/** The window: programs as moai on their two platforms, the AI providers and the money, and a panel beside them. */
import { Ask, Button, IconButton, Moai, Panel, Problem as Wrong } from "@noah/ui";
import { CloudOff, Download, RefreshCw, Settings as Gear } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { api, onOverview, onSelfUpdate, type Overview, type Problem, type Program, type SelfUpdate } from "./api";
import { problemText, translator, type Key, type Language, type T } from "./i18n";
import { outdated, stance, status } from "./model";
import { AskPanel, MoneyPage, useMoney } from "./MoneyPage";
import { moaiOf, ProgramPanel } from "./ProgramPanel";
import { ProvidersPage } from "./ProvidersPage";
import { SettingsPanel } from "./SettingsPanel";
import { Hill, Sky } from "./Sky";

type Page = "programs" | "ai" | "money";
const PAGES: ReadonlyArray<readonly [Page, Key]> = [["programs", "page.programs"], ["ai", "page.ai"], ["money", "money.title"]];

/** The hills behind the first platform and in front of it. */
const PLATFORMS = [
  ["extensions", "M0 60V34C170 6 330 2 520 22S900 50 1200 14V60Z"],
  ["toolkits", "M0 60V18C220 46 420 40 640 22S1040 6 1200 30V60Z"],
] as const;

function statusText(program: Program, t: T): string {
  const { key, percent } = status(program);
  return t(key, percent === undefined ? {} : { percent });
}

function Platform({ title, hill, programs, chosen, onChoose, t }: {
  title: string; hill: string; programs: Program[]; chosen: string | null; onChoose: (id: string) => void; t: T;
}) {
  return (
    <section className="platform" aria-label={title}>
      <Hill d={hill} />
      <h2>{title}</h2>
      <ul>
        {programs.map((program) => {
          const { percent } = status(program);
          return (
            <li key={program.id}>
              <button type="button" className="program" aria-pressed={chosen === program.id} onClick={() => onChoose(program.id)}>
                <span className="ground">
                  <Moai of={moaiOf(program.id)} size={118} state={stance(program)} filled={percent} />
                </span>
                <span className="plinth">
                  <span className="program-name">{program.name}</span>
                  <span className="program-state" data-update={program.update ? "" : undefined} data-running={program.running ? "" : undefined}>{statusText(program, t)}</span>
                </span>
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

export function App() {
  const [overview, setOverview] = useState<Overview | null>(null);
  const [failed, setFailed] = useState(false);
  const [self, setSelf] = useState<SelfUpdate>({ step: "idle" });
  const [page, setPage] = useState<Page>("programs");
  const [settings, setSettings] = useState(false);
  const [chosen, setChosen] = useState("microphone");
  const [problem, setProblem] = useState<{ id: string; problem: Problem } | null>(null);

  const [asking, setAsking] = useState(false);
  const [notUpdated, setNotUpdated] = useState<string | null>(null);

  const money = useMoney(page === "money");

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

  const program = overview.programs.find((item) => item.id === chosen);
  const shown = problem?.id === chosen ? problem.problem : program?.problem;
  const time = overview.checkedAt && new Date(overview.checkedAt).toLocaleTimeString(language, { hour: "2-digit", minute: "2-digit" });
  const offline = overview.programs.some((item) => item.problem === "offline");
  const go = (to: Page) => { setPage(to); setSettings(false); };
  const keepTang = overview.programs.find((item) => item.id === "keeptang");

  const side = settings ? (
    <SettingsPanel overview={overview} self={self} t={t} onChanged={load} />
  ) : page === "programs" && program ? (
    <ProgramPanel key={program.id} program={program} state={statusText(program, t)} problem={shown ? problemText(language, shown) : null} oneTray={overview.settings.oneTray} language={language} t={t} run={(work) => run(program.id, work)} onMoney={() => go("money")} />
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
          <Button kind="primary" icon={Download} disabled={working} onClick={() => (open.length > 0 ? setAsking(true) : updateAll(true))}>{t("updateAll", { count: all.length + newer })}</Button>
        ) : (self.step === "ready" || self.step === "available") && (
          <Button kind="primary" onClick={() => void api.installSelfUpdate()}>{t("updateSelf", { version: self.version })}</Button>
        )}
        <span className="checked" role="status">
          {offline && <CloudOff size={15} aria-hidden="true" />}
          {overview.checking ? t("checking") : time ? t("checkedAt", { time }) : t("neverChecked")}
        </span>
        <Button icon={RefreshCw} turning={overview.checking} disabled={overview.checking} onClick={() => void api.check()}>{t("check")}</Button>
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
        <main className="scene">
          <Sky />
          {PLATFORMS.map(([section, hill]) => (
            <Platform key={section} title={t(section)} hill={hill} programs={overview.programs.filter((item) => item.section === section)} chosen={settings ? null : chosen} onChoose={(id) => { setChosen(id); setSettings(false); }} t={t} />
          ))}
        </main>
      ) : (
        <main>
          {page === "ai" ? <ProvidersPage language={language} t={t} />
            : <MoneyPage money={money} language={language} syncs={keepTang?.android === false} t={t} onKeepTang={keepTang?.installed ? () => run("keeptang", api.open("keeptang")) : null} />}
        </main>
      )}
      {side && <Panel edge="side">{side}</Panel>}
    </div>
  );
}
