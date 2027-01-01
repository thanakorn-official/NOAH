/** The AIs all programs share: command line programs with an account, and APIs with a key. First those that can be
 *  used, then what else can be had. */
import { Bones, Box, Button, Empty, Item, Logo, Moai, Page, Problem as Wrong, Progress, Section, Tile, type Toast } from "@noah/ui";
import { Download, RefreshCw, Server } from "@noah/ui/signs";
import { useCallback, useEffect, useRef, useState } from "react";
import { api, onProviders, type Problem, type Providers } from "../api";
import { problemText, type Key, type Language, type T } from "../i18n";
import { AddApi } from "./AddApi";
import { ApiCard } from "./ApiCard";
import { CliCard } from "./CliCard";
import { CliSide } from "./CliSide";
import { statueOf } from "../programs/pictures";

const NOTES: Partial<Record<string, Key>> = { gemini: "cli.gemini", qwen: "cli.qwen", ollama: "cli.ollama" };

function useProviders() {
  const [providers, setProviders] = useState<Providers | null>(null);
  const [looking, setLooking] = useState(false);
  const last = useRef(0);
  const load = useCallback(() => { api.providers().then(setProviders, () => undefined); }, []);
  const look = useCallback((fresh: boolean) => {
    last.current = Date.now();
    setLooking(true);
    void api.lookForProviders(fresh).finally(() => { setLooking(false); load(); });
  }, [load]);
  useEffect(() => {
    load();
    look(false);
    const stop = onProviders(load);
    // Signing in happens in another window; coming back shows how it went.
    const back = () => { if (Date.now() - last.current > 5_000) look(false); };
    window.addEventListener("focus", back);
    return () => {
      window.removeEventListener("focus", back);
      void stop.then((off) => off());
    };
  }, [load, look]);
  return { providers, looking, load, look };
}

export function AiPage({ language, say, t }: { language: Language; say: (toast: Omit<Toast, "id">) => void; t: T }) {
  const { providers, looking, load, look } = useProviders();
  const [wrong, setWrong] = useState<{ id: string; problem: Problem } | null>(null);
  /** The program whose accounts are open, and the API that is being added. */
  const [managing, setManaging] = useState<string | null>(null);
  const [adding, setAdding] = useState<string | null>(null);

  // What goes wrong is told where it was asked for.
  const run = (id: string, work: Promise<void>) => {
    setWrong(null);
    return work.catch((problem: Problem) => setWrong({ id, problem })).finally(load);
  };
  const clis = providers?.clis ?? [];
  const here = clis.filter(({ installed }) => installed);
  const missing = clis.filter(({ installed }) => !installed);
  const apis = providers?.apis ?? [];
  const busy = clis.some(({ work }) => work);
  const managed = here.find(({ id }) => id === managing);
  const problemOf = (item: { id: string; problem: Problem | null }) => {
    const problem = wrong?.id === item.id ? wrong.problem : item.problem;
    return problem && problemText(language, problem);
  };
  const waiting = !providers || (!providers.looked && here.length + apis.length === 0);

  return (
    <>
      <Page title={t("page.ai")} lead={t("providers.lead")} actions={<Button icon={RefreshCw} turning={looking} disabled={looking} onClick={() => look(true)}>{t(looking ? "checking" : "providers.look")}</Button>}>
        <Section title={t("ai.yours")}>
          {waiting ? <Bones count={2} label={t("cli.looking")} /> : here.length + apis.length === 0 ? (
            <Empty picture={<Moai of={statueOf("noah")} size={132} />} title={t("ai.none")} text={t("ai.noneHint")} />
          ) : (
            <ul className="ais">
              {here.map((cli) => (
                <CliCard key={cli.id} cli={cli} problem={managing === cli.id ? null : problemOf(cli)} language={language} t={t} run={(work) => void run(cli.id, work)} onManage={() => setManaging(cli.id)} />
              ))}
              {apis.map((item, at) => (
                <ApiCard key={item.id} item={item} first={at === 0} alone={apis.length === 1} problem={problemOf(item)} t={t} run={(work) => void run(item.id, work)} />
              ))}
            </ul>
          )}
        </Section>
        {!waiting && missing.length > 0 && (
          <Section title={t("ai.more")} hint={t("cli.hint")}>
            <Box label={t("ai.more")}>
              {missing.map((cli) => {
                const note = NOTES[cli.id];
                const problem = problemOf(cli);
                return (
                  <Item key={cli.id} picture={<Tile off><Logo of={cli.id} name={cli.name} size={24} /></Tile>} title={<>{cli.name} <span className="by">{cli.maker}</span></>}
                    text={note ? t(note) : cli.needsNode ? t("cli.needsNode") : undefined}
                    end={cli.work ? <Progress text={t(`cli.${cli.work}`)} /> : <Button small kind="soft" icon={Download} disabled={busy} aria-label={`${t("install")} ${cli.name}`} onClick={() => void run(cli.id, api.installCli(cli.id))}>{t("install")}</Button>}>
                    {problem && <Wrong>{problem}</Wrong>}
                  </Item>
                );
              })}
            </Box>
          </Section>
        )}
        {providers && (
          <Section title={t("api.add")} hint={t("api.addHint")}>
            <ul className="presets">
              {providers.presets.map((preset) => (
                <li key={preset.id}><Button onClick={() => setAdding(preset.id)}><Logo of={preset.id} name={preset.name} size={20} /><span>{preset.name}</span></Button></li>
              ))}
              <li><Button icon={Server} onClick={() => setAdding("")}><span>{t("api.own")}</span></Button></li>
            </ul>
          </Section>
        )}
      </Page>
      {managed && <CliSide cli={managed} busy={busy} problem={problemOf(managed)} language={language} t={t} run={(work) => run(managed.id, work)} onClose={() => setManaging(null)} />}
      {adding !== null && (
        <AddApi preset={providers?.presets.find(({ id }) => id === adding)} language={language} t={t} onClose={() => setAdding(null)}
          onDone={(name) => { setAdding(null); say({ text: t("api.done", { name }) }); load(); }} />
      )}
    </>
  );
}
