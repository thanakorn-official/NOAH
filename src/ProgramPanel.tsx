import { Download, ExternalLink, Play, Trash2, type LucideIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { api, type Program, type Qr } from "./api";
import type { Language, T } from "./i18n";
import { actions, type Action } from "./model";
import { blocks } from "./notes";
import { Switch } from "./Switch";

const ICON: Record<Action, LucideIcon> = { open: Play, install: Download, update: Download, link: ExternalLink };

function QrCode({ id, label }: { id: string; label: string }) {
  const [code, setCode] = useState<Qr | null>(null);
  useEffect(() => {
    api.qr(id).then(setCode, () => setCode(null));
  }, [id]);
  if (!code) return null;
  const path = code.dots.map((dark, i) => (dark ? `M${i % code.size} ${Math.floor(i / code.size)}h1v1h-1z` : "")).join("");
  // The quiet border a camera needs is part of the picture.
  return (
    <figure className="qr">
      <svg viewBox={`-3 -3 ${code.size + 6} ${code.size + 6}`} role="img" aria-label={label} shapeRendering="crispEdges"><path d={path} /></svg>
      <figcaption>{label}</figcaption>
    </figure>
  );
}

export function ProgramPanel({ program, state, problem, language, t, run }: {
  program: Program; state: string; problem: string | null; language: Language; t: T; run: (work: Promise<void>) => void;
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
      <h2>{program.name}</h2>
      <p className="summary">{program.summary[language]}</p>
      {problem && <p className="problem" role="alert">{problem}</p>}
      {program.android && latest && <QrCode id={id} label={t("scan")} />}
      <div className="actions">
        {program.work && <p className="working" role="status">{state}</p>}
        {actions(program).map((action, index) => {
          const Icon = ICON[action];
          return (
            <button key={action} type="button" className={index === 0 && !program.android ? "primary" : undefined} onClick={act[action]}>
              <Icon size={16} aria-hidden="true" />{label[action]}
            </button>
          );
        })}
      </div>
      {program.soon && <p className="hint">{t("soonHint")}</p>}
      {program.android && <p className="hint">{t("phoneUpdates")}</p>}
      {!program.android && latest?.manual && <p className="hint">{t("pageHint")}</p>}
      {program.update && program.running && byNoah && !program.work && <p className="hint">{t("waits")}</p>}

      {(installed || latest) && (
        <dl>
          {installed && <><dt>{t("version")}</dt><dd>{installed}</dd></>}
          {latest && latest.version !== installed && <><dt>{t("latest")}</dt><dd>{latest.version}</dd></>}
        </dl>
      )}
      {installed && byNoah && (
        <Switch label={t("autoUpdate")} on={program.autoUpdate} onChange={(on) => run(api.setAutoUpdate(id, on))} />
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
          <div className="ask" role="alertdialog" aria-label={t("uninstall")}>
            <p>{t("uninstallAsk", { name: program.name })}{program.running && ` ${t("uninstallRunning")}`}</p>
            <div className="actions">
              <button type="button" className="danger" onClick={() => { setAsking(false); run(api.uninstall(id)); }}>{t("uninstall")}</button>
              <button type="button" autoFocus onClick={() => setAsking(false)}>{t("cancel")}</button>
            </div>
          </div>
        ) : (
          <button type="button" className="quiet" onClick={() => setAsking(true)}><Trash2 size={15} aria-hidden="true" />{t("uninstall")}</button>
        )
      )}
    </>
  );
}
