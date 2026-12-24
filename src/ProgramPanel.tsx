import { Actions, Ask, Button, Hint, Problem, Switch, type Icon } from "@noah/ui";
import { Download, ExternalLink, Play, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { api, type Program, type Qr } from "./api";
import type { Language, T } from "./i18n";
import { actions, type Action } from "./model";
import { blocks } from "./notes";

const ICON: Record<Action, Icon> = { open: Play, install: Download, update: Download, link: ExternalLink };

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
      {problem && <Problem>{problem}</Problem>}
      {program.android && latest && <QrCode id={id} label={t("scan")} />}
      <Actions fill>
        {program.work && <p className="working" role="status">{state}</p>}
        {actions(program).map((action, index) => (
          <Button key={action} kind={index === 0 && !program.android ? "primary" : "plain"} icon={ICON[action]} onClick={act[action]}>{label[action]}</Button>
        ))}
      </Actions>
      {program.soon && <Hint>{t("soonHint")}</Hint>}
      {program.android && <Hint>{t("phoneUpdates")}</Hint>}
      {!program.android && latest?.manual && <Hint>{t("pageHint")}</Hint>}
      {program.update && program.running && byNoah && !program.work && <Hint>{t("waits")}</Hint>}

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
          <Ask danger text={t("uninstallAsk", { name: program.name }) + (program.running ? ` ${t("uninstallRunning")}` : "")}>
            <Button kind="danger" onClick={() => { setAsking(false); run(api.uninstall(id)); }}>{t("uninstall")}</Button>
            <Button autoFocus onClick={() => setAsking(false)}>{t("cancel")}</Button>
          </Ask>
        ) : (
          <Button kind="quiet" icon={Trash2} onClick={() => setAsking(true)}>{t("uninstall")}</Button>
        )
      )}
    </>
  );
}
