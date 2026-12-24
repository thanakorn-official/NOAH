/** The AI providers all programs share: command line programs with an account, and APIs with a key. */
import { Download, ExternalLink, LogIn, RefreshCw, Trash2 } from "lucide-react";
import { useCallback, useEffect, useId, useRef, useState } from "react";
import { api, onProviders, type Api, type Cli, type Limit, type Problem, type Providers } from "./api";
import { problemText, type Key, type Language, type T } from "./i18n";
import { cliState, resetText, windowText } from "./model";

const NOTES: Partial<Record<string, Key>> = { gemini: "cli.gemini", qwen: "cli.qwen", ollama: "cli.ollama" };
const OWN = "own";

function Meter({ limit, language, t }: { limit: Limit; language: Language; t: T }) {
  const name = windowText(limit, t);
  return (
    <li className="meter" data-full={limit.usedPercent >= 90 ? "" : undefined}>
      <span>{name}</span>
      <span className="track" role="meter" aria-label={name} aria-valuenow={limit.usedPercent} aria-valuemin={0} aria-valuemax={100}>
        <span style={{ width: `${limit.usedPercent}%` }} />
      </span>
      <b>{limit.usedPercent}%</b>
      {limit.resetsAt !== null && <span className="resets">{t("usage.resets", { time: resetText(limit.resetsAt, Date.now(), language) })}</span>}
    </li>
  );
}

function CliRow({ cli, looked, busy, language, t, run }: {
  cli: Cli; looked: boolean; busy: boolean; language: Language; t: T; run: (work: Promise<void>) => void;
}) {
  const state = cliState(cli, looked);
  const note = NOTES[cli.id];
  const plan = cli.usage?.plan ?? cli.plan;
  const details = [cli.version, plan && plan.charAt(0).toUpperCase() + plan.slice(1)].filter(Boolean).join(", ");
  return (
    <li className="provider">
      <span className="pebble" data-state={state} aria-hidden="true" />
      <div className="provider-text">
        <h3>{cli.name} <span>{cli.maker}</span></h3>
        <p role="status">{cli.work ? t(`cli.${cli.work}`) : t(`cli.${state}`)}{!cli.work && details && <span className="details">{details}</span>}</p>
        {note && <p className="hint">{t(note)}</p>}
        {!cli.installed && cli.needsNode && looked && <p className="hint">{t("cli.needsNode")}</p>}
        {cli.problem && <p className="problem" role="alert">{problemText(language, cli.problem)}</p>}
        {cli.usage && cli.usage.limits.length > 0 && (
          <ul className="meters">
            {cli.usage.limits.map((limit) => <Meter key={`${limit.minutes}${limit.scope}`} limit={limit} language={language} t={t} />)}
          </ul>
        )}
      </div>
      {state === "missing" && (
        <button type="button" disabled={busy} aria-label={`${t("install")} ${cli.name}`} onClick={() => run(api.installCli(cli.id))}>
          <Download size={16} aria-hidden="true" />{t("install")}
        </button>
      )}
      {(state === "signedOut" || state === "present") && (
        <button type="button" aria-label={`${t("cli.signIn")} ${cli.name}`} onClick={() => run(api.signInCli(cli.id))}>
          <LogIn size={16} aria-hidden="true" />{t("cli.signIn")}
        </button>
      )}
    </li>
  );
}

function ApiRow({ item, first, language, t, run }: { item: Api; first: boolean; language: Language; t: T; run: (work: Promise<void>) => void }) {
  const id = useId();
  const [model, setModel] = useState(item.model ?? "");
  const [asking, setAsking] = useState(false);
  const keep = (value: string) => {
    if (value.trim() !== (item.model ?? "")) run(api.chooseApiModel(item.id, value));
  };
  return (
    <li className="provider">
      <span className="pebble" data-state={item.problem ? "signedOut" : "ready"} aria-hidden="true" />
      <div className="provider-text">
        <h3>{item.name} {first && <span>{t("api.first")}</span>}</h3>
        <p className="details address">{item.url}</p>
        {item.problem && <p className="problem" role="alert">{problemText(language, item.problem)}</p>}
        <label className="field" htmlFor={id}>{t("api.model")}</label>
        <input id={id} list={`${id}-models`} value={model} placeholder={t("api.chooseModel")} spellCheck={false}
          onChange={(event) => { setModel(event.target.value); if (item.models.includes(event.target.value)) keep(event.target.value); }}
          onBlur={() => keep(model)} onKeyDown={(event) => { if (event.key === "Enter") keep(model); }} />
        <datalist id={`${id}-models`}>{item.models.map((name) => <option key={name} value={name} />)}</datalist>
        {!item.model && <p className="hint">{t("api.modelHint")}</p>}
      </div>
      <div className="provider-actions">
        {!first && <button type="button" onClick={() => run(api.preferApi(item.id))}>{t("api.prefer")}</button>}
        <button type="button" className={asking ? "danger" : undefined} aria-label={`${t(asking ? "api.removeAsk" : "api.remove")} ${item.name}`}
          onBlur={() => setAsking(false)} onClick={() => (asking ? run(api.disconnectApi(item.id)) : setAsking(true))}>
          <Trash2 size={16} aria-hidden="true" />{t(asking ? "api.removeAsk" : "api.remove")}
        </button>
      </div>
    </li>
  );
}

function AddApi({ providers, language, t, onDone }: { providers: Providers; language: Language; t: T; onDone: () => void }) {
  const id = useId();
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
          <button key={item.id} type="button" aria-pressed={chosen === item.id} onClick={() => { setChosen(chosen === item.id ? null : item.id); setProblem(null); }}>{item.name}</button>
        ))}
      </div>
      {chosen && (
        <form key={chosen} onSubmit={(event) => { event.preventDefault(); connect(new FormData(event.currentTarget)); }}>
          {preset ? <p className="details address">{preset.url}</p> : (
            <>
              <label className="field" htmlFor={`${id}-name`}>{t("api.name")}</label>
              <input id={`${id}-name`} name="name" maxLength={40} autoFocus />
              <label className="field" htmlFor={`${id}-url`}>{t("api.url")}</label>
              <input id={`${id}-url`} name="url" required placeholder="https://example.com/v1" spellCheck={false} aria-describedby={`${id}-hint`} />
              <p id={`${id}-hint`} className="hint">{t("api.urlHint")}</p>
            </>
          )}
          {local ? <p className="hint">{t("api.localHint", { name: preset.name })}</p> : (
            <>
              <label className="field" htmlFor={`${id}-key`}>{t(preset ? "api.key" : "api.keyMaybe")}</label>
              <input id={`${id}-key`} name="key" type="password" autoComplete="off" required={preset !== undefined} autoFocus={preset !== undefined} aria-describedby={`${id}-key-hint`} />
              <p id={`${id}-key-hint`} className="hint">{t("api.keyHint")}</p>
            </>
          )}
          {problem && <p className="problem" role="alert">{problemText(language, problem)}</p>}
          <div className="actions">
            <button type="submit" className="primary" disabled={trying}>{t(trying ? "api.trying" : "api.connect")}</button>
            {preset && !local && <button type="button" onClick={() => void api.openKeyPage(preset.id)}><ExternalLink size={16} aria-hidden="true" />{t("api.getKey")}</button>}
          </div>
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
        <button type="button" disabled={looking} onClick={() => look(true)}>
          <RefreshCw size={16} aria-hidden="true" data-turning={looking ? "" : undefined} />{t(looking ? "checking" : "providers.look")}
        </button>
      </div>
      <p className="lead">{t("providers.lead")}</p>
      {problem && <p className="problem" role="alert">{problemText(language, problem)}</p>}
      <section aria-label={t("cli.title")}>
        <h2>{t("cli.title")}</h2>
        <p className="hint">{t("cli.hint")}</p>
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
