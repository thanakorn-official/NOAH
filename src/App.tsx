/** The window: programs standing on their two platforms, and a panel about the chosen one or the settings. */
import { Button, IconButton, Panel, Stone } from "@noah/ui";
import { BatteryMedium, Bot, CalendarDays, CloudOff, LayoutGrid, MessageCircle, Mic, MonitorSmartphone, Power, RefreshCw, Settings as Gear, Wallet, type LucideIcon } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { api, onOverview, onSelfUpdate, type Overview, type Problem, type Program, type SelfUpdate } from "./api";
import moai from "./assets/moai.png";
import { problemText, translator, type Language, type T } from "./i18n";
import { stance, status } from "./model";
import { AskPanel, MoneyPage, useMoney } from "./MoneyPage";
import { ProgramPanel } from "./ProgramPanel";
import { ProvidersPage } from "./ProvidersPage";
import { SettingsPanel } from "./SettingsPanel";

const ICONS: Record<string, LucideIcon> = {
  workspace: Bot, chat: MessageCircle, deck: LayoutGrid, keeptang: Wallet, microphone: Mic, cast: MonitorSmartphone, killterminal: Power,
  calendar: CalendarDays, battery: BatteryMedium,
};

const SETTINGS = "settings";
const MONEY = "money";

function statusText(program: Program, t: T): string {
  const { key, percent } = status(program);
  return t(key, percent === undefined ? {} : { percent });
}

function Platform({ title, programs, chosen, onChoose, t }: {
  title: string; programs: Program[]; chosen: string; onChoose: (id: string) => void; t: T;
}) {
  return (
    <section className="platform" aria-label={title}>
      <h2>{title}</h2>
      <ul>
        {programs.map((program) => {
          const Icon = ICONS[program.id] ?? LayoutGrid;
          const { percent } = status(program);
          return (
            <li key={program.id}>
              <button type="button" className="program" aria-pressed={chosen === program.id} onClick={() => onChoose(program.id)}>
                <span className="ground">
                  <Stone state={stance(program)} busy={program.work !== null} filled={percent}>
                    <Icon size={30} strokeWidth={1.75} />
                  </Stone>
                </span>
                <span className="program-name">{program.name}</span>
                <span className="program-state" data-update={program.update ? "" : undefined}>{statusText(program, t)}</span>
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
  const [chosen, setChosen] = useState("microphone");
  const [problem, setProblem] = useState<{ id: string; problem: Problem } | null>(null);

  const money = useMoney(chosen === MONEY);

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

  const program = overview.programs.find((item) => item.id === chosen);
  const shown = problem?.id === chosen ? problem.problem : program?.problem;
  const time = overview.checkedAt && new Date(overview.checkedAt).toLocaleTimeString(language, { hour: "2-digit", minute: "2-digit" });
  const offline = overview.programs.some((item) => item.problem === "offline");

  return (
    <div className="app">
      <header className="top">
        <img src={moai} alt="" width={34} height={34} />
        <h1>NOAH</h1>
        <span className="spacer" />
        {(self.step === "ready" || self.step === "available") && (
          <Button kind="primary" onClick={() => void api.installSelfUpdate()}>{t("updateSelf", { version: self.version })}</Button>
        )}
        <span className="checked" role="status">
          {offline && <CloudOff size={15} aria-hidden="true" />}
          {overview.checking ? t("checking") : time ? t("checkedAt", { time }) : t("neverChecked")}
        </span>
        <Button icon={RefreshCw} turning={overview.checking} disabled={overview.checking} onClick={() => void api.check()}>{t("check")}</Button>
        <IconButton name={t("settings")} icon={Gear} aria-pressed={chosen === SETTINGS} onClick={() => setChosen(chosen === SETTINGS ? "microphone" : SETTINGS)} />
      </header>
      <main>
        {chosen === SETTINGS ? <ProvidersPage language={language} t={t} /> : chosen === MONEY ? <MoneyPage money={money} language={language} syncs={overview.programs.some((item) => item.id === "keeptang" && !item.android)} t={t} onBack={() => setChosen("keeptang")} /> : (["extensions", "toolkits"] as const).map((section) => (
          <Platform key={section} title={t(section)} programs={overview.programs.filter((item) => item.section === section)} chosen={chosen} onChoose={setChosen} t={t} />
        ))}
      </main>
      <Panel edge="side">
        {program ? (
          <ProgramPanel key={program.id} program={program} state={statusText(program, t)} problem={shown ? problemText(language, shown) : null} language={language} t={t} run={(work) => run(program.id, work)} onMoney={() => setChosen(MONEY)} />
        ) : chosen === MONEY ? (
          <AskPanel money={money} t={t} onConnect={() => setChosen(SETTINGS)} />
        ) : (
          <SettingsPanel overview={overview} self={self} t={t} onChanged={load} />
        )}
      </Panel>
    </div>
  );
}
