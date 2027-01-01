/** The window: where one can go, the open page, and what is asked, found or said over it. */
import { Button, Dialog, Finder, Moai, Shell, Toasts, useToasts, type Found, type Place } from "@noah/ui";
import { Download, FolderLock, LayoutGrid, Moon, Plug, RefreshCw, Search, Settings as Gear, Sun, SunMoon, Wallet } from "@noah/ui/signs";
import { useEffect, useState } from "react";
import { AiPage } from "./ai/AiPage";
import { api, type Settings } from "./api";
import { FilesPage } from "./files/FilesPage";
import { problemText, translator, type Key, type Language } from "./i18n";
import { MoneyPage } from "./money/MoneyPage";
import { names, outdated } from "./programs/model";
import { statueOf } from "./programs/pictures";
import { ProgramsPage, statusText } from "./programs/ProgramsPage";
import { usePrograms } from "./programs/usePrograms";
import { SettingsPage } from "./settings/SettingsPage";

type PageId = "programs" | "ai" | "files" | "money" | "settings";
const PLACES: ReadonlyArray<Omit<Place<PageId>, "name" | "short"> & { name: Key; short: Key }> = [
  { id: "programs", name: "page.programs", short: "page.programs", icon: LayoutGrid },
  { id: "ai", name: "page.ai", short: "page.aiShort", icon: Plug },
  { id: "files", name: "page.files", short: "page.filesShort", icon: FolderLock },
  { id: "money", name: "page.money", short: "page.money", icon: Wallet },
];
const THEMES = [["auto", SunMoon], ["light", Sun], ["dark", Moon]] as const;

export function App() {
  const { toasts, say, drop } = useToasts();
  const { overview, failed, self, orders, problemOf } = usePrograms(say);
  const [page, setPage] = useState<PageId>("programs");
  /** The program whose details are open. */
  const [details, setDetails] = useState<string | null>(null);
  const [asking, setAsking] = useState(false);
  const [finding, setFinding] = useState(false);

  const language: Language = overview?.settings.language ?? "th";
  const theme = overview?.settings.theme ?? "auto";
  useEffect(() => {
    document.documentElement.lang = language;
    document.documentElement.dataset.theme = theme;
  }, [language, theme]);
  useEffect(() => {
    const down = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return;
      const to = [...PLACES.map(({ id }) => id), "settings" as const][Number(event.key) - 1];
      if (event.key.toLowerCase() !== "k" && !to) return;
      event.preventDefault();
      // Something that has to be settled first stays in front.
      if (document.querySelector("dialog[open]")) return;
      if (to) go(to);
      else setFinding(true);
    };
    window.addEventListener("keydown", down);
    return () => window.removeEventListener("keydown", down);
  }, []);

  const t = translator(language);
  if (!overview) return failed ? <p className="fatal" role="alert">{t("loadFailed")}</p> : null;

  function go(to: PageId) {
    setPage(to);
    setDetails(null);
  }
  const { programs, settings } = overview;
  const { all, open } = outdated(programs);
  const newer = self.step === "ready" || self.step === "available" ? 1 : 0;
  const working = programs.some(({ work }) => work);
  const updateAll = (openToo: boolean) => { setAsking(false); orders.runMany(api.updateAll(openToo)); };
  const askUpdateAll = () => (open.length > 0 ? setAsking(true) : updateAll(true));
  const save = (part: Partial<Settings>) => void api.saveSettings({ ...settings, ...part }).catch(() => say({ text: problemText(language, "disk"), tone: "danger" })).finally(orders.load);
  const settingsPlace: Place<PageId> = { id: "settings", name: t("settings"), icon: Gear };

  const found = (): Found[] => [
    ...programs.map((program): Found => ({
      id: program.id, kind: t("page.programs"), title: program.name, hint: program.installed && !program.work ? t("open") : statusText(program, t), picture: <Moai of={statueOf(program.id)} size={30} />,
      run: () => { if (program.installed && !program.work) orders.run(program, api.open(program.id)); else { go("programs"); setDetails(program.id); } },
    })),
    ...[...PLACES.map(({ id, name, icon }) => ({ id, name: t(name), icon })), settingsPlace].map(({ id, name, icon: Sign }, at): Found => ({ id, kind: t("find.places"), title: name, picture: <Sign size={20} />, keys: `Ctrl ${at + 1}`, run: () => go(id) })),
    ...(all.length + newer > 0 && !working ? [{ id: "updateAll", kind: t("find.orders"), title: t("updateAllYes"), hint: t("news.title", { count: all.length + newer }), picture: <Download size={20} />, run: askUpdateAll }] : []),
    { id: "check", kind: t("find.orders"), title: t("check"), picture: <RefreshCw size={20} />, run: () => void api.check() },
    ...THEMES.filter(([one]) => one !== theme).map(([one, Sign]): Found => ({ id: `theme ${one}`, kind: t("find.orders"), title: t("find.theme", { theme: t(`theme.${one}`) }), picture: <Sign size={20} />, run: () => save({ theme: one }) })),
  ];

  return (
    <>
      <Shell brand={<><Moai of={statueOf("noah")} size={38} /><span>NOAH</span></>} label={t("pages")} skip={t("skip")} at={page} onGo={go}
        search={{ name: t("find"), keys: "Ctrl K", icon: Search, run: () => setFinding(true) }}
        places={PLACES.map((place) => ({ ...place, name: t(place.name), short: t(place.short), ...(place.id === "programs" ? { count: all.length + newer, counted: t("news.title", { count: all.length + newer }) } : {}) }))}
        foot={[settingsPlace]}>
        {page === "programs" ? (
          <ProgramsPage overview={overview} self={self} problemOf={problemOf} orders={orders} details={details} language={language} t={t}
            onDetails={setDetails} onUpdateAll={askUpdateAll} onAi={() => go("ai")} onMoney={() => go("money")} />
        ) : page === "ai" ? <AiPage language={language} say={say} t={t} />
          : page === "files" ? <FilesPage language={language} say={say} t={t} onAi={() => go("ai")} />
          : page === "money" ? <MoneyPage programs={programs} orders={orders} language={language} say={say} t={t} onAi={() => go("ai")} />
          : <SettingsPage overview={overview} self={self} t={t} save={save} say={say} onChanged={orders.load} />}
      </Shell>
      {asking && open.length > 0 && !working && (
        <Dialog title={t("updateAllYes")} text={t("updateAllAsk", { names: names(open) })} close={{ name: t("cancel"), run: () => setAsking(false) }}
          actions={<>
            {all.length > open.length && <Button onClick={() => updateAll(false)}>{t("updateClosed", { count: all.length - open.length })}</Button>}
            <Button kind="primary" onClick={() => updateAll(true)}>{t("updateAllYes")}</Button>
          </>} />
      )}
      {finding && <Finder items={found()} label={t("find.what")} nothing={t("find.nothing")} onClose={() => setFinding(false)} />}
      <Toasts toasts={toasts} closeName={t("close")} onDrop={drop} />
    </>
  );
}
