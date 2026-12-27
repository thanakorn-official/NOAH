import { Actions, Ask, Button, Hint, Moai, MOAIS, MARK_NAMES, Problem, QrCode, Switch, type Icon, type MarkName, type MoaiName } from "@noah/ui";
import { ChartColumn, Download, ExternalLink, Play, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { api, type Program, type Qr } from "./api";
import type { Language, T } from "./i18n";
import { actions, stance, status, type Action } from "./model";
import { blocks } from "./notes";

/** A program the catalogue has and @noah/ui has no picture of yet is shown as NOAH's own moai. */
export const moaiOf = (id: string): MoaiName => MOAIS.find((name) => name === id) ?? "noah";
export const markOf = (id: string): MarkName => MARK_NAMES.find((name) => name === id) ?? "noah";

export const ICON: Record<Action, Icon> = { open: Play, install: Download, update: Download, link: ExternalLink };

function Link({ id, label }: { id: string; label: string }) {
  const [code, setCode] = useState<Qr | null>(null);
  useEffect(() => {
    api.qr(id).then(setCode, () => setCode(null));
  }, [id]);
  if (!code) return null;
  return (
    <figure className="qr">
      <QrCode {...code} label={label} />
      <figcaption>{label}</figcaption>
    </figure>
  );
}

export function ProgramPanel({ program, state, problem, oneTray, language, t, run, onMoney }: {
  program: Program; state: string; problem: string | null; oneTray: boolean; language: Language; t: T; run: (work: Promise<void>) => void; onMoney: () => void;
}) {
  const [asking, setAsking] = useState(false);
  const { id, latest, installed } = program;
  const byNoah = latest !== null && !latest.manual;

  const act: Record<Action, () => void> = {
    open: () => run(api.open(id)),
    install: () => run(api.install(id)),
    update: () => run(api.install(id)),
    link: () => run(api.openLink(id)),
  };
  const label: Record<Action, string> = {
    open: t("open"),
    install: t("install"),
    update: t("update", { version: latest?.version ?? "" }),
    link: t(program.android ? "toApk" : "toPage"),
  };

  return (
    <>
      <div className="portrait" data-of={id}><Moai of={moaiOf(id)} size={156} state={stance(program)} filled={status(program).percent} /></div>
      <h2>{program.name}</h2>
      <p className="summary">{program.summary[language]}</p>
      {problem && <Problem>{problem}</Problem>}
      {program.android && latest && <Link id={id} label={t("scan")} />}
      <Actions fill>
        {program.work && <p className="working" role="status">{state}</p>}
        {actions(program).map((action, index) => (
          <Button key={action} kind={index === 0 && !program.android ? "primary" : "plain"} icon={ICON[action]} onClick={act[action]}>{label[action]}</Button>
        ))}
      </Actions>
      {id === "keeptang" && <Actions fill><Button icon={ChartColumn} onClick={onMoney}>{t("money.open")}</Button></Actions>}
      {program.soon && <Hint>{t("soonHint")}</Hint>}
      {program.movedTo && <Hint>{t("movedHint", { name: program.name, to: program.movedTo })}</Hint>}
      {program.phone && !program.android && <Link id={id} label={t("scan")} />}
      {program.phone && <Hint>{t("phoneUpdates")}</Hint>}
      {!program.android && latest?.manual && <Hint>{t("pageHint")}</Hint>}
      {program.update && program.running && byNoah && !program.work && <Hint>{t("waits")}</Hint>}

      {(installed || latest) && (
        <dl>
          {installed && <><dt>{t("version")}</dt><dd>{installed}</dd></>}
          {latest && latest.version !== installed && <><dt>{t("latest")}</dt><dd>{latest.version}</dd></>}
        </dl>
      )}
      {installed && byNoah && (
        <Switch label={t("autoUpdate")} on={program.autoUpdate} onChange={(on) => run(api.setAutoUpdate([id], on))} />
      )}
      {installed && program.tray && oneTray && (
        <Switch label={t("ownTray")} hint={t("ownTrayHint")} on={program.ownTray} onChange={(on) => run(api.setOwnTray([id], on))} />
      )}
      {latest?.notes && (
        <section className="notes">
          <h3>{t("whatsNew", { version: latest.version })}</h3>
          {blocks(latest.notes).map((block, index) => (
            block.kind === "heading" ? <h4 key={index}>{block.text}</h4>
              : block.kind === "text" ? <p key={index}>{block.text}</p>
                : <ul key={index}>{block.items.map((item, at) => <li key={at}>{item}</li>)}</ul>
          ))}
        </section>
      )}
      {installed && !program.work && (
        asking ? (
          <Ask danger text={t("uninstallAsk", { name: program.name }) + (program.running ? ` ${t("uninstallRunning")}` : "")} close={{ name: t("cancel"), run: () => setAsking(false) }}>
            <Button kind="danger" onClick={() => { setAsking(false); run(api.uninstall(id)); }}>{t("uninstall")}</Button>
          </Ask>
        ) : (
          <Button kind="quiet" icon={Trash2} onClick={() => setAsking(true)}>{t("uninstall")}</Button>
        )
      )}
    </>
  );
}
