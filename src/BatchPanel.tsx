/** What can be done with several chosen programs at once. */
import { Actions, Ask, Button, Hint, IconButton, Mark, Problem, Switch } from "@noah/ui";
import { Download, Play, Trash2, X } from "lucide-react";
import { useState } from "react";
import { api, type Program } from "./api";
import type { T } from "./i18n";
import { statusText } from "./Island";
import { alike, batch } from "./model";
import { markOf } from "./ProgramPanel";

const names = (programs: readonly Program[]) => programs.map(({ name }) => name).join(", ");
const ids = (programs: readonly Program[]) => programs.map(({ id }) => id);

export function BatchPanel({ programs, problem, oneTray, busy, t, run, onDrop }: {
  programs: Program[]; problem: string | null; oneTray: boolean; busy: boolean; t: T;
  /** Runs an order that may answer with the names it did not work for. */
  run: (work: Promise<string[] | void>) => void; onDrop: (id: string) => void;
}) {
  const [asking, setAsking] = useState<"update" | "uninstall" | null>(null);
  const { install, update, open, installed, inTray, elsewhere } = batch(programs);
  const closing = update.filter(({ running }) => running);
  const start = (work: Promise<string[] | void>) => { setAsking(null); run(work); };
  const close = { name: t("cancel"), run: () => setAsking(null) };

  return (
    <>
      <h2>{t("batch.title", { count: programs.length })}</h2>
      {problem && <Problem>{problem}</Problem>}
      {asking === "update" ? (
        <Ask danger text={t("updateAllAsk", { names: names(closing) })} close={close}>
          <Button kind="primary" onClick={() => start(api.installMany(ids(update)))}>{t("batch.update", { count: update.length })}</Button>
        </Ask>
      ) : (
        <Actions fill>
          {install.length > 0 && <Button kind="primary" icon={Download} disabled={busy} onClick={() => start(api.installMany(ids(install)))}>{t("batch.install", { count: install.length })}</Button>}
          {update.length > 0 && <Button kind={install.length > 0 ? "plain" : "primary"} icon={Download} disabled={busy} onClick={() => (closing.length > 0 ? setAsking("update") : start(api.installMany(ids(update))))}>{t("batch.update", { count: update.length })}</Button>}
          {open.length > 0 && <Button icon={Play} onClick={() => start(Promise.all(open.map(({ id }) => api.open(id))).then(() => undefined))}>{t("batch.open", { count: open.length })}</Button>}
        </Actions>
      )}
      <ul className="batch">
        {programs.map((program) => (
          <li key={program.id}>
            <Mark of={markOf(program.id)} size={34} />
            <span>{program.name}<small>{statusText(program, t)}</small></span>
            <IconButton kind="quiet" icon={X} name={t("batch.drop", { name: program.name })} onClick={() => onDrop(program.id)} />
          </li>
        ))}
      </ul>
      {elsewhere.length > 0 && <Hint>{t("batch.elsewhere", { names: names(elsewhere) })}</Hint>}
      {installed.length > 0 && (
        <section className="batch-settings">
          <h3>{t("batch.settings")}</h3>
          <Switch label={t("autoUpdate")} on={alike(installed.map(({ autoUpdate }) => autoUpdate))} onChange={(on) => run(api.setAutoUpdate(ids(installed), on))} />
          {oneTray && inTray.length > 0 && <Switch label={t("ownTray")} hint={inTray.length < installed.length ? t("batch.only", { names: names(inTray) }) : t("batch.ownTrayHint")} on={alike(inTray.map(({ ownTray }) => ownTray))} onChange={(on) => run(api.setOwnTray(ids(inTray), on))} />}
          {install.length > 0 && <Hint>{t("batch.only", { names: names(installed) })}</Hint>}
        </section>
      )}
      {installed.length > 0 && (asking === "uninstall" ? (
        <Ask danger text={t("batch.uninstallAsk", { names: names(installed) }) + (installed.some(({ running }) => running) ? ` ${t("uninstallRunning")}` : "")} close={close}>
          <Button kind="danger" onClick={() => start(api.uninstallMany(ids(installed)))}>{t("batch.uninstall", { count: installed.length })}</Button>
        </Ask>
      ) : (
        <Button kind="quiet" icon={Trash2} disabled={busy} onClick={() => setAsking("uninstall")}>{t("batch.uninstall", { count: installed.length })}</Button>
      ))}
    </>
  );
}
