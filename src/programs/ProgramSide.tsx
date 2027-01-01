/** More about one program: what it is for, everything that can be done with it, and what is new in it. */
import { Actions, Badge, Box, Button, Dialog, Hint, Ledge, Moai, Problem, Progress, QrCode, Side, Switch } from "@noah/ui";
import { ChartColumn, Trash2 } from "@noah/ui/signs";
import { useEffect, useState } from "react";
import { api, type Problem as Wrong, type Program, type Qr } from "../api";
import { problemText, type Language, type T } from "../i18n";
import { actions, stance, status, wants, type Action } from "./model";
import { blocks } from "./notes";
import { ICON, statueOf } from "./pictures";
import type { Orders } from "./usePrograms";

function PhoneLink({ id, label }: { id: string; label: string }) {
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

export function ProgramSide({ program, problem, oneTray, orders, language, t, onMoney, onClose }: {
  program: Program; problem: Wrong | null; oneTray: boolean; orders: Orders; language: Language; t: T; onMoney: () => void; onClose: () => void;
}) {
  const [asking, setAsking] = useState<"uninstall" | null>(null);
  const { id, name, latest, installed, running, work } = program;
  const byNoah = latest !== null && !latest.manual;
  const run = (order: Promise<void>) => orders.run(program, order);
  const { key, percent } = status(program);
  const want = wants(program);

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
    <Side of={id} title={name} close={{ name: t("closeDetails"), run: onClose }}>
      <Ledge><Moai of={statueOf(id)} unit={66} state={stance(program)} filled={percent} /></Ledge>
      <div>
        {want ? <Badge tone={want.tone}>{t(want.key)}</Badge> : running && <Badge dot tone="good">{t("state.running")}</Badge>}
        <p>{program.summary[language]}</p>
      </div>
      {problem && <Problem>{problemText(language, problem)}</Problem>}
      {program.android && latest && <PhoneLink id={id} label={t("scan")} />}
      {work ? <Progress text={t(key, { percent: percent ?? 0 })} percent={percent} /> : (
        <Actions fill>
          {actions(program).map((action, index) => (
            <Button key={action} kind={index === 0 && !program.android ? "primary" : "plain"} icon={ICON[action]} onClick={act[action]}>{label[action]}</Button>
          ))}
          {id === "keeptang" && <Button icon={ChartColumn} onClick={onMoney}>{t("money.open")}</Button>}
        </Actions>
      )}
      {program.update && running && byNoah && !work && <Hint>{t("waits")}</Hint>}
      {program.soon && <Hint>{t("soonHint")}</Hint>}
      {program.movedTo && <Hint>{t("news.movedHint", { name, to: program.movedTo })}</Hint>}
      {!program.android && latest?.manual && <Hint>{t("pageHint")}</Hint>}
      {program.phone && !program.android && <PhoneLink id={id} label={t("scan")} />}
      {program.phone && <Hint>{t("phoneUpdates")}</Hint>}

      {installed && (byNoah || (program.tray && oneTray)) && (
        <Box plain>
          {byNoah && <Switch label={t("autoUpdate")} on={program.autoUpdate} onChange={(on) => run(api.setAutoUpdate([id], on))} />}
          {program.tray && oneTray && <Switch label={t("ownTray")} hint={t("ownTrayHint")} on={program.ownTray} onChange={(on) => run(api.setOwnTray([id], on))} />}
        </Box>
      )}
      {(installed || latest) && (
        <dl className="facts">
          {installed && <><dt>{t("version")}</dt><dd>{installed}</dd></>}
          {latest && latest.version !== installed && <><dt>{t("latest")}</dt><dd>{latest.version}</dd></>}
        </dl>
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
      {installed && !work && <Button kind="quiet" tone="danger" flush icon={Trash2} onClick={() => setAsking("uninstall")}>{t("uninstall")}</Button>}
      {asking === "uninstall" && (
        <Dialog danger title={t("uninstallAsk", { name })} text={`${t("uninstallHint")}${running ? ` ${t("uninstallRunning")}` : ""}`} close={{ name: t("cancel"), run: () => setAsking(null) }}
          actions={<Button kind="danger" onClick={() => { setAsking(null); run(api.uninstall(id)); }}>{t("uninstall")}</Button>} />
      )}
    </Side>
  );
}
