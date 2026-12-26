/** What the AIs may do with the files of this PC: how much, which AIs, and which other PCs. */
import { Actions, Ask, Button, Choice, Field, Hint, IconButton, Logo, Panel, Problem as Wrong, Switch } from "@noah/ui";
import { FolderPlus, KeyRound, Link2, Minus, Plus, Unplug, X } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { api, onHands, type Hands, type Helper, type Level, type Pair, type PairProblem, type Problem, type Refusal, type Rights } from "./api";
import { pairText, problemText, refusalText, type Language, type T } from "./i18n";
import { folderOf, nameOf } from "./hands";

export function useHands(open: boolean): { hands: Hands | null; load: () => void } {
  const [hands, setHands] = useState<Hands | null>(null);
  const load = useCallback(() => { api.hands().then(setHands, () => undefined); }, []);
  useEffect(() => {
    if (!open) return;
    load();
    // Which AIs are on this PC is known once it was looked through.
    void api.lookForProviders(false).then(load, () => undefined);
    const stop = onHands(load);
    return () => { void stop.then((off) => off()); };
  }, [open, load]);
  return { hands, load };
}

type Asking = "full" | "commands" | null;

function Access({ rights, language, t, onChanged }: { rights: Rights; language: Language; t: T; onChanged: () => void }) {
  const [asking, setAsking] = useState<Asking>(null);
  const [problem, setProblem] = useState<Refusal | null>(null);
  const change = (part: Partial<Rights>) => {
    setAsking(null);
    setProblem(null);
    void api.handsAllow({ ...rights, ...part }).catch(setProblem).finally(onChanged);
  };
  const level = (next: Level) => {
    if (next === "full" && rights.level !== "full") setAsking("full");
    else change({ level: next });
  };
  const add = () => void api.handsPick().then((path) => {
    if (path) change({ folders: [...rights.folders.filter((folder) => folder.path !== path), { path, edit: false }] });
  });
  return (
    <section aria-labelledby="access">
      <h2 id="access">{t("hands.access")}</h2>
      <Choice label={t("hands.level")} value={rights.level} onPick={level}
        options={[["off", t("hands.off")], ["folders", t("hands.folders")], ["full", t("hands.full")]]} />
      <Hint>{t(`hands.${rights.level}Hint`)}</Hint>
      {asking === "full" && (
        <Ask danger text={t("hands.fullAsk")} close={{ name: t("cancel"), run: () => setAsking(null) }}>
          <Button kind="danger" onClick={() => change({ level: "full" })}>{t("hands.fullYes")}</Button>
        </Ask>
      )}
      {problem && <Wrong close={{ name: t("cancel"), run: () => setProblem(null) }}>{refusalText(language, problem)}</Wrong>}
      {rights.level === "folders" && (
        <div className="hands-folders">
          <ul>
            {rights.folders.map((folder) => (
              <li key={folder.path}>
                <span title={folder.path}>{nameOf(folder.path)}<small>{folderOf(folder.path)}</small></span>
                <label className="hands-edit">
                  <input type="checkbox" checked={folder.edit} onChange={(event) => change({ folders: rights.folders.map((one) => (one === folder ? { ...one, edit: event.target.checked } : one)) })} />
                  {t("hands.edit")}
                </label>
                <IconButton kind="quiet" icon={X} name={`${t("hands.dropFolder")} ${folder.path}`} onClick={() => change({ folders: rights.folders.filter((one) => one !== folder) })} />
              </li>
            ))}
          </ul>
          <Actions><Button kind={rights.folders.length === 0 ? "primary" : "plain"} icon={FolderPlus} onClick={add}>{t("hands.addFolder")}</Button></Actions>
        </div>
      )}
      {rights.level !== "off" && (
        <Switch label={t("hands.commands")} hint={t("hands.commandsHint")} on={rights.commands} onChange={(on) => (on ? setAsking("commands") : change({ commands: false }))} />
      )}
      {asking === "commands" && (
        <Ask danger text={t("hands.commandsAsk")} close={{ name: t("cancel"), run: () => setAsking(null) }}>
          <Button kind="danger" onClick={() => change({ commands: true })}>{t("hands.commandsYes")}</Button>
        </Ask>
      )}
      <p className="hands-note">{t("hands.sent")}</p>
      <Hint>{t("hands.closed")}</Hint>
    </section>
  );
}

function Helpers({ helpers, language, t, onChanged }: { helpers: Helper[]; language: Language; t: T; onChanged: () => void }) {
  const [working, setWorking] = useState<string | null>(null);
  const [problem, setProblem] = useState<{ id: string; problem: Problem } | null>(null);
  const set = (id: string, on: boolean) => {
    setWorking(id);
    setProblem(null);
    void api.setHelper(id, on).catch((error: Problem) => setProblem({ id, problem: error })).finally(() => { setWorking(null); onChanged(); });
  };
  return (
    <section aria-labelledby="helpers">
      <h2 id="helpers">{t("hands.helpers")}</h2>
      <Hint>{t("hands.helpersHint")}</Hint>
      <ul>
        {helpers.map(({ id, name, has }) => (
          <li key={id} className="provider">
            <span className="provider-logo"><Logo of={id} name={name} size={26} /></span>
            <div className="provider-text">
              <h3>{name}</h3>
              <p role="status">{t(working === id ? "hands.working" : `hands.has.${has}`)}</p>
              {problem?.id === id && <Wrong>{problemText(language, problem.problem)}</Wrong>}
            </div>
            <div className="provider-actions">
              {has !== "all" && <Button icon={Plus} disabled={working !== null} aria-label={`${t("hands.give")} ${name}`} onClick={() => set(id, true)}>{t("hands.give")}</Button>}
              {has !== "none" && <Button icon={Minus} disabled={working !== null} aria-label={`${t("hands.take")} ${name}`} onClick={() => set(id, false)}>{t("hands.take")}</Button>}
            </div>
          </li>
        ))}
      </ul>
      <Hint>{t("hands.chat")}</Hint>
    </section>
  );
}

function PairRow({ pair, hands, t, onRemove }: { pair: Pair; hands: Hands; t: T; onRemove: () => void }) {
  const [asking, setAsking] = useState(false);
  const { waiting, online, address, key } = pair;
  return (
    <li className="partner">
      <i data-on={online && !waiting ? "" : undefined} aria-hidden="true" />
      <div>
        <h3>{pair.name ?? t("pair.waiting")}</h3>
        {!waiting && <p>{t(online ? "pair.online" : "pair.offline")}{address && <span className="details">{address}</span>}</p>}
        {waiting && key && (
          <div className="partner-key">
            <p>{t("pair.how")}</p>
            <dl>
              <dt>{t("pair.address")}</dt><dd>{hands.addresses.length > 0 ? hands.addresses.join(` ${t("pair.or")} `) : t("pair.noNetwork")}</dd>
              <dt>{t("pair.key")}</dt><dd>{key}</dd>
            </dl>
          </div>
        )}
        {asking && (
          <Ask danger text={t("pair.removeAsk", { name: pair.name ?? "" })} close={{ name: t("cancel"), run: () => setAsking(false) }}>
            <Button kind="danger" onClick={onRemove}>{t("pair.remove")}</Button>
          </Ask>
        )}
      </div>
      {!asking && <Button icon={waiting ? X : Unplug} onClick={() => (waiting ? onRemove() : setAsking(true))}>{t(waiting ? "pair.drop" : "pair.remove")}</Button>}
    </li>
  );
}

function Pairs({ hands, language, t, onChanged }: { hands: Hands; language: Language; t: T; onChanged: () => void }) {
  const [joining, setJoining] = useState(false);
  const [working, setWorking] = useState(false);
  const [problem, setProblem] = useState<PairProblem | null>(null);
  const run = (work: Promise<unknown>, then?: () => void) => {
    setProblem(null);
    setWorking(true);
    void work.then(then, setProblem).finally(() => { setWorking(false); onChanged(); });
  };
  const waiting = hands.pairs.some((pair) => pair.waiting);
  return (
    <section aria-labelledby="pairs">
      <h2 id="pairs">{t("pair.title")}</h2>
      <Hint>{t("pair.hint", { name: hands.pc })}</Hint>
      {hands.pairs.length > 0 && (
        <ul>{hands.pairs.map((pair) => <PairRow key={pair.id} pair={pair} hands={hands} t={t} onRemove={() => run(api.pairRemove(pair.id))} />)}</ul>
      )}
      {hands.pairs.length > 0 && hands.port === null && <Wrong>{pairText(language, "port")}</Wrong>}
      {problem && !joining && <Wrong close={{ name: t("cancel"), run: () => setProblem(null) }}>{pairText(language, problem)}</Wrong>}
      {joining ? (
        <form onSubmit={(event) => {
          event.preventDefault();
          const form = new FormData(event.currentTarget);
          run(api.pairJoin(String(form.get("address") ?? ""), String(form.get("key") ?? "")), () => setJoining(false));
        }}>
          <Panel>
            <Field label={t("pair.address")} name="address" required autoFocus placeholder="192.168.1.20" hint={t("pair.addressHint")} />
            <Field label={t("pair.key")} name="key" required placeholder="XXXXX-XXXXX-XXXXX-XXXXX" />
            {problem && <Wrong>{pairText(language, problem)}</Wrong>}
            <Actions>
              <Button type="submit" kind="primary" icon={Link2} disabled={working}>{t(working ? "pair.joining" : "pair.join")}</Button>
              <Button onClick={() => { setJoining(false); setProblem(null); }}>{t("pair.drop")}</Button>
            </Actions>
          </Panel>
        </form>
      ) : (
        <Actions>
          {!waiting && <Button icon={KeyRound} disabled={working} onClick={() => run(api.pairInvite())}>{t("pair.invite")}</Button>}
          <Button icon={Link2} disabled={working} onClick={() => { setProblem(null); setJoining(true); }}>{t("pair.enter")}</Button>
        </Actions>
      )}
      <Hint>{t("pair.network")}</Hint>
    </section>
  );
}

export function HandsPage({ hands, load, language, t }: { hands: Hands | null; load: () => void; language: Language; t: T }) {
  if (!hands) return null;
  return (
    <div className="providers hands">
      <div className="providers-top"><h2>{t("hands.title")}</h2></div>
      <p className="lead">{t("hands.lead")}</p>
      <Access rights={hands.rights} language={language} t={t} onChanged={load} />
      <Helpers helpers={hands.helpers} language={language} t={t} onChanged={load} />
      <Pairs hands={hands} language={language} t={t} onChanged={load} />
    </div>
  );
}
