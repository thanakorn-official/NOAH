/** What there is to do about the programs, above them: new versions, a program that moved into another, no internet.
 *  Nothing when all is well. */
import { Actions, Box, Button, Hint, Item, Moai, Note, Progress, type SelfUpdate } from "@noah/ui";
import { CloudOff, CornerDownRight, Download, Play, Plug, RefreshCw } from "@noah/ui/signs";
import { useState } from "react";
import { api, type Overview, type Program } from "../api";
import type { Key, T } from "../i18n";
import { headline, outdated, status } from "./model";
import { statueOf } from "./pictures";
import type { Orders } from "./usePrograms";

const STEPS: ReadonlyArray<readonly [title: Key, text: Key]> = [["step.pick", "step.pickHint"], ["step.install", "step.installHint"], ["step.open", "step.openHint"]];

/** Before the first program is here: how it goes. */
export function FirstSteps({ t, onAi }: { t: T; onAi: () => void }) {
  return (
    <section className="first" aria-label={t("steps")}>
      <Moai of={statueOf("noah")} unit={74} />
      <h2>{t("steps")}</h2>
      <ol>
        {STEPS.map(([title, text], index) => (
          <li key={title}><b aria-hidden="true">{index + 1}</b><div><h3>{t(title)}</h3><Hint>{t(text)}</Hint></div></li>
        ))}
      </ol>
      <Note icon={Plug} title={t("steps.ai")} text={t("steps.aiHint")}><Button onClick={onAi}>{t("page.ai")}</Button></Note>
    </section>
  );
}

const fromTo = (name: string, from: string, to: string, t: T) => <>{name} <span className="versions">{t("news.fromTo", { from, to })}</span></>;

export function Attention({ overview: { programs, version, checking }, self, orders, t, onUpdateAll, onDetails }: {
  overview: Overview; self: SelfUpdate; orders: Orders; t: T; onUpdateAll: () => void; onDetails: (id: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const { all } = outdated(programs);
  const own = self.step === "ready" || self.step === "available" || self.step === "downloading" ? self : null;
  const count = all.length + (own ? 1 : 0);
  const working = programs.some(({ work }) => work);
  const offline = programs.some(({ problem }) => problem === "offline");
  const moved = programs.filter(({ movedTo }) => movedTo);

  const update = (program: Program) => {
    // An open program would be closed for it, which its details say first.
    if (program.running) onDetails(program.id);
    else orders.run(program, api.install(program.id));
  };
  const alone = count === 1;
  // While they are being updated the list says how far each has come.
  const listed = alone || open || all.some(({ work }) => work);
  const rows = (
    <Box label={t("news.title", { count })}>
      {all.map((program) => (
        <Item key={program.id} picture={<Moai of={statueOf(program.id)} size={40} />} title={fromTo(program.name, program.installed ?? "", program.latest?.version ?? "", t)}
          text={program.latest && headline(program.latest.notes)}
          end={program.work ? <Progress text={t(status(program).key, { percent: status(program).percent ?? 0 })} percent={status(program).percent} /> : (
            <>
              <Button small kind="quiet" onClick={() => onDetails(program.id)}>{t("whatIsNew")}</Button>
              <Button small kind={alone ? "primary" : "soft"} disabled={working} aria-label={`${t("updateShort")} ${program.name}`} onClick={() => update(program)}>{t("updateShort")}</Button>
            </>
          )} />
      ))}
      {own && (
        <Item picture={<Moai of={statueOf("noah")} size={40} />} title={fromTo("NOAH", version, own.version, t)} text={t("news.selfHint")}
          end={own.step === "downloading" ? <Progress text={t("state.downloading", { percent: own.percent })} percent={own.percent} />
            : <Button small kind={alone ? "primary" : "soft"} disabled={working} aria-label={`${t("updateShort")} NOAH`} onClick={() => void api.installSelfUpdate()}>{t("updateShort")}</Button>} />
      )}
    </Box>
  );

  return (
    <>
      {offline && (
        <Note tone="warn" icon={CloudOff} title={t("news.offline")} text={t("news.offlineHint")}>
          <Button icon={RefreshCw} turning={checking} disabled={checking} onClick={() => void api.check()}>{t("again")}</Button>
        </Note>
      )}
      {count > 0 && (
        <section className="news" aria-label={t("news.title", { count })}>
          <header>
            {!listed && <span className="news-marks" aria-hidden="true">{[...all.map(({ id }) => id), ...(own ? ["noah"] : [])].slice(0, 4).map((id) => <Moai key={id} of={statueOf(id)} unit={19} />)}</span>}
            <div>
              <h2>{t("news.title", { count })}</h2>
              {!listed && <Hint>{[...all.map(({ name }) => name), ...(own ? ["NOAH"] : [])].join(", ")}</Hint>}
            </div>
            {!alone && (
              <Actions>
                {!working && <Button kind="quiet" aria-expanded={open} onClick={() => setOpen(!open)}>{t(open ? "news.less" : "news.more")}</Button>}
                <Button kind="primary" icon={Download} disabled={working} onClick={onUpdateAll}>{t("updateAllYes")}</Button>
              </Actions>
            )}
          </header>
          {listed && rows}
        </section>
      )}
      {moved.map((program) => {
        const to = programs.find(({ name }) => name === program.movedTo);
        return (
          <Note key={program.id} tone="warn" icon={CornerDownRight} title={t("news.moved", { name: program.name, to: program.movedTo ?? "" })} text={t("news.movedHint", { name: program.name, to: program.movedTo ?? "" })}>
            {to?.installed && <Button icon={Play} onClick={() => orders.run(to, api.open(to.id))}>{t("openIt", { name: to.name })}</Button>}
            <Button onClick={() => onDetails(program.id)}>{t("details")}</Button>
          </Note>
        );
      })}
    </>
  );
}
