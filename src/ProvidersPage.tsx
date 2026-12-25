/** The AI providers all programs share: command line programs with an account, and APIs with a key. */
import { Actions, Button, Field, Hint, Logo, Meters, Panel, Problem as Wrong } from "@noah/ui";
import { Download, ExternalLink, LogIn, RefreshCw, Settings2, Trash2 } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { api, onProviders, type Api, type Cli, type Problem, type Providers } from "./api";
import { CliManage } from "./CliManage";
import { problemText, type Key, type Language, type T } from "./i18n";
import { cliState, resetText, windowText } from "./model";

const NOTES: Partial<Record<string, Key>> = { gemini: "cli.gemini", qwen: "cli.qwen", ollama: "cli.ollama" };
const OWN = "own";

function CliRow({ cli, looked, busy, language, t, run }: {
  cli: Cli; looked: boolean; busy: boolean; language: Language; t: T; run: (work: Promise<void>) => void;
}) {
  const [managing, setManaging] = useState(false);
  const state = cliState(cli, looked);
  const note = NOTES[cli.id];
  const plan = cli.usage?.plan ?? cli.plan;
  const details = [cli.version, plan && plan.charAt(0).toUpperCase() + plan.slice(1)].filter(Boolean).join(", ");
  return (
    <li className="provider">
      <span className="provider-logo" data-off={state === "missing" || state === "looking" ? "" : undefined}><Logo of={cli.id} name={cli.name} size={26} /></span>
      <div className="provider-text">
        <h3>{cli.name} <span>{cli.maker}</span></h3>
        <p role="status">{cli.work ? t(`cli.${cli.work}`) : cli.waiting ? t("cli.waiting") : t(`cli.${state}`)}{!cli.work && !cli.waiting && details && <span className="details">{details}</span>}</p>
        {note && <Hint>{t(note)}</Hint>}
        {!cli.installed && cli.needsNode && looked && <Hint>{t("cli.needsNode")}</Hint>}
        {cli.problem && <Wrong>{problemText(language, cli.problem)}</Wrong>}
        {cli.usage && cli.usage.limits.length > 0 && (
          <Meters items={cli.usage.limits.map((limit) => ({
            name: windowText(limit, t),
            percent: limit.usedPercent,
            note: limit.resetsAt === null ? undefined : t("usage.resets", { time: resetText(limit.resetsAt, Date.now(), language) }),
          }))} />
        )}
      </div>
      {state === "missing" && (
        <Button icon={Download} disabled={busy} aria-label={`${t("install")} ${cli.name}`} onClick={() => run(api.installCli(cli.id))}>{t("install")}</Button>
      )}
      {cli.installed && !cli.work && (
        <div className="provider-actions">
          {(state === "signedOut" || state === "present") && (
            <Button icon={LogIn} aria-label={`${t("cli.signIn")} ${cli.name}`} onClick={() => run(api.signInCli(cli.id))}>{t("cli.signIn")}</Button>
          )}
          <Button icon={Settings2} aria-expanded={managing} aria-label={`${t("cli.manage")} ${cli.name}`} onClick={() => setManaging(!managing)}>{t("cli.manage")}</Button>
        </div>
      )}
      {managing && cli.installed && !cli.work && <CliManage cli={cli} busy={busy} t={t} run={run} />}
    </li>
  );
}

function ApiRow({ item, first, language, t, run }: { item: Api; first: boolean; language: Language; t: T; run: (work: Promise<void>) => void }) {
  const [model, setModel] = useState(item.model ?? "");
  const [asking, setAsking] = useState(false);
  const keep = (value: string) => {
    if (value.trim() !== (item.model ?? "")) run(api.chooseApiModel(item.id, value));
  };
  return (
    <li className="provider">
      <span className="provider-logo"><Logo of={item.id} name={item.name} size={26} /></span>
      <div className="provider-text">
        <h3>{item.name} {first && <span>{t("api.first")}</span>}</h3>
        <p className="details address">{item.url}</p>
        {item.problem && <Wrong>{problemText(language, item.problem)}</Wrong>}
        <Field label={t("api.model")} value={model} placeholder={t("api.chooseModel")} suggestions={item.models} hint={item.model ? undefined : t("api.modelHint")}
          onChange={(event) => { setModel(event.target.value); if (item.models.includes(event.target.value)) keep(event.target.value); }}
          onBlur={() => keep(model)} onKeyDown={(event) => { if (event.key === "Enter") keep(model); }} />
      </div>
      <div className="provider-actions">
        {!first && <Button onClick={() => run(api.preferApi(item.id))}>{t("api.prefer")}</Button>}
        <Button kind={asking ? "danger" : "plain"} icon={Trash2} aria-label={`${t(asking ? "api.removeAsk" : "api.remove")} ${item.name}`}
          onBlur={() => setAsking(false)} onClick={() => (asking ? run(api.disconnectApi(item.id)) : setAsking(true))}>
          {t(asking ? "api.removeAsk" : "api.remove")}
        </Button>
      </div>
    </li>
  );
}

function AddApi({ providers, language, t, onDone }: { providers: Providers; language: Language; t: T; onDone: () => void }) {
  const [chosen, setChosen] = useState<string | null>(null);
  const [problem, setProblem] = useState<Problem | null>(null);
  const [trying, setTrying] = useState(false);
  const preset = providers.presets.find((item) => item.id === chosen);
  const local = preset !== undefined && preset.keyPage === null;

  const connect = (form: FormData) => {
    const text = (name: string) => String(form.get(name) ?? "");
    setTrying(true);
    setProblem(null);
    api.connectApi({ preset: preset?.id ?? null, name: text("name"), url: text("url"), key: text("key") })
      .then(() => { setChosen(null); onDone(); }, setProblem)
      .finally(() => setTrying(false));
  };

  return (
    <div className="add">
      <h3>{t("api.add")}</h3>
      <div className="presets">
        {[...providers.presets, { id: OWN, name: t("api.own") }].map((item) => (
          <Button key={item.id} aria-pressed={chosen === item.id} onClick={() => { setChosen(chosen === item.id ? null : item.id); setProblem(null); }}>{item.id !== OWN && <Logo of={item.id} name={item.name} size={18} />}{item.name}</Button>
        ))}
      </div>
      {chosen && (
        <form key={chosen} onSubmit={(event) => { event.preventDefault(); connect(new FormData(event.currentTarget)); }}>
          <Panel>
          {preset ? <p className="details address">{preset.url}</p> : (
            <>
              <Field label={t("api.name")} name="name" maxLength={40} autoFocus />
              <Field label={t("api.url")} name="url" required placeholder="https://example.com/v1" hint={t("api.urlHint")} />
            </>
          )}
          {local ? <Hint>{t("api.localHint", { name: preset.name })}</Hint> : (
            <Field label={t(preset ? "api.key" : "api.keyMaybe")} name="key" type="password" required={preset !== undefined} autoFocus={preset !== undefined} hint={t("api.keyHint")} />
          )}
          {problem && <Wrong>{problemText(language, problem)}</Wrong>}
          <Actions>
            <Button type="submit" kind="primary" disabled={trying}>{t(trying ? "api.trying" : "api.connect")}</Button>
            {preset && !local && <Button icon={ExternalLink} onClick={() => void api.openKeyPage(preset.id)}>{t("api.getKey")}</Button>}
          </Actions>
          </Panel>
        </form>
      )}
    </div>
  );
}

export function ProvidersPage({ language, t }: { language: Language; t: T }) {
  const [providers, setProviders] = useState<Providers | null>(null);
  const [problem, setProblem] = useState<Problem | null>(null);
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

  if (!providers) return null;
  // An install tells its own problem in its row.
  const run = (work: Promise<void>) => { setProblem(null); void work.catch(setProblem).finally(load); };
  const busy = providers.clis.some((cli) => cli.work);
  const install = (work: Promise<void>) => { void work.catch((error: Problem) => { if (error === "busy") setProblem(error); }).finally(load); };

  return (
    <div className="providers">
      <div className="providers-top">
        <h2>{t("providers")}</h2>
        <Button icon={RefreshCw} turning={looking} disabled={looking} onClick={() => look(true)}>{t(looking ? "checking" : "providers.look")}</Button>
      </div>
      <p className="lead">{t("providers.lead")}</p>
      {problem && <Wrong>{problemText(language, problem)}</Wrong>}
      <section aria-label={t("cli.title")}>
        <h2>{t("cli.title")}</h2>
        <Hint>{t("cli.hint")}</Hint>
        <ul>
          {providers.clis.map((cli) => (
            <CliRow key={cli.id} cli={cli} looked={providers.looked} busy={busy} language={language} t={t} run={cli.installed ? run : install} />
          ))}
        </ul>
      </section>
      <section aria-label={t("api.title")}>
        <h2>{t("api.title")}</h2>
        {providers.apis.length > 0 && (
          <ul>
            {providers.apis.map((item, at) => <ApiRow key={item.id} item={item} first={at === 0} language={language} t={t} run={run} />)}
          </ul>
        )}
        <AddApi providers={providers} language={language} t={t} onDone={load} />
      </section>
    </div>
  );
}
