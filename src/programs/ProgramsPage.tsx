/** The programs: what there is to do about them, and each with the one thing to do next with it. */
import { Badge, Button, Hint, Page, Pick, Progress, Section, Stand, clock, useMarquee, type SelfUpdate } from "@noah/ui";
import { RefreshCw } from "lucide-react";
import { useState } from "react";
import { api, type Overview, type Problem, type Program } from "../api";
import { type Key, type Language, type T } from "../i18n";
import { Attention, FirstSteps } from "./Attention";
import { first, outdated, stance, status, wants, type Action } from "./model";
import { ICON, moaiOf } from "./pictures";
import { ProgramSide } from "./ProgramSide";
import { SelectionBar } from "./SelectionBar";
import type { Orders } from "./usePrograms";

export function statusText(program: Program, t: T): string {
  const { key, percent } = status(program);
  return t(key, percent === undefined ? {} : { percent });
}

const LABEL: Record<Action, Key> = { open: "open", install: "install", update: "updateShort", link: "toGet" };

/** A main program stands tall over its words; a tool lies beside them. */
function Tile({ program, large, chosen, language, t, onClick, onToggle, onDo }: {
  program: Program; large: boolean; chosen: boolean; language: Language; t: T;
  onClick: (event: React.MouseEvent) => void; onToggle: () => void; onDo: (action: Action) => void;
}) {
  const { id, name, work, running } = program;
  const { percent } = status(program);
  const next = first(program);
  const want = wants(program);
  const badge = want && <Badge tone={want.tone}>{t(want.key)}</Badge>;
  // Said with pauses: from the parts alone a screen reader makes one long word.
  const said = [name, running && t("state.running"), want && t(want.key), (large || !want) && program.short[language]].filter(Boolean).join(", ");
  return (
    <li className="program" data-large={large ? "" : undefined} data-id={id} data-chosen={chosen ? "" : undefined}>
      <button type="button" className="program-pick" aria-label={said} onClick={onClick}>
        <Stand of={moaiOf(id)} size={large ? 134 : 74} state={stance(program)} filled={percent} />
        <span className="program-text">
          <span className="program-name">{name}{running && (large ? <Badge dot tone="good">{t("state.running")}</Badge> : <i className="live" role="img" aria-label={t("state.running")} title={t("state.running")} />)}</span>
          {!large && badge ? badge : <span className="program-short">{program.short[language]}</span>}
        </span>
        {large && badge}
      </button>
      <Pick name={t("choose", { name })} on={chosen} onChange={onToggle} />
      <div className="program-do" data-own-click="">
        {work ? <Progress text={statusText(program, t)} percent={percent} />
          : next ? <Button small kind={next === "open" ? "plain" : "soft"} icon={ICON[next]} aria-label={`${t(LABEL[next])} ${name}`} onClick={() => onDo(next)}>{t(LABEL[next])}</Button>
          : <span className="program-short">{statusText(program, t)}</span>}
      </div>
    </li>
  );
}

export function ProgramsPage({ overview, self, problemOf, orders, details, language, t, onDetails, onUpdateAll, onAi, onMoney }: {
  overview: Overview; self: SelfUpdate; problemOf: (program: Program) => Problem | null; orders: Orders;
  /** The program whose details are open. */
  details: string | null; language: Language; t: T;
  onDetails: (id: string | null) => void; onUpdateAll: () => void; onAi: () => void; onMoney: () => void;
}) {
  const { programs, checking, checkedAt, settings } = overview;
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const choose = (next: ReadonlySet<string>) => {
    setChosen(next);
    if (next.size > 0) onDetails(null);
  };
  const { ground, box, shown, click, toggle } = useMarquee({ ids: programs.map(({ id }) => id), chosen, choose, onPick: onDetails, onGround: () => onDetails(null) });

  /** From the tile itself. What would close an open program, or needs the phone, is settled in the details. */
  const act = (program: Program, action: Action) => {
    if ((action === "update" && program.running) || (action === "link" && program.android)) return onDetails(program.id);
    orders.run(program, action === "open" ? api.open(program.id) : action === "link" ? api.openLink(program.id) : api.install(program.id));
  };

  // One that went into another program is not counted any more, also where it is still installed.
  const all = programs.filter(({ movedTo }) => !movedTo);
  const here = all.filter(({ installed }) => installed).length;
  const offline = programs.some(({ problem }) => problem === "offline");
  const settled = here > 0 && !offline && checkedAt !== null && outdated(programs).all.length === 0 && self.step !== "ready" && self.step !== "available";
  const time = checkedAt && clock(checkedAt, language);
  const picked = programs.filter(({ id }) => chosen.has(id));
  const open = programs.find(({ id }) => id === details);

  return (
    <>
      <Page title={t("page.programs")}
        lead={here === 0 ? t("programs.lead") : `${t("programs.count", { count: here, all: all.length })}${settled ? ` ${t("programs.settled")}` : ""}`}
        actions={<>
          <span className="checked" role="status">{checking ? t("checking") : time ? t("checkedAt", { time }) : t("neverChecked")}</span>
          <Button icon={RefreshCw} turning={checking} disabled={checking} onClick={() => void api.check()}>{t("check")}</Button>
        </>}>
        {here === 0 && <FirstSteps t={t} onAi={onAi} />}
        <Attention overview={overview} self={self} orders={orders} t={t} onUpdateAll={onUpdateAll} onDetails={onDetails} />
        {(["extensions", "toolkits"] as const).map((section) => (
          <Section key={section} title={t(section)} also={t(`${section}.hint`)}>
            <ul className={section === "extensions" ? "tiles" : "cards"}>
              {programs.filter((program) => program.section === section).map((program) => (
                <Tile key={program.id} program={program} large={section === "extensions"} chosen={shown.has(program.id)} language={language} t={t}
                  onClick={(event) => click(program.id, event)} onToggle={() => toggle(program.id)} onDo={(action) => act(program, action)} />
              ))}
            </ul>
          </Section>
        ))}
        {here > 0 && <Hint>{t("programs.many")}</Hint>}
        <div ref={ground} hidden />
      </Page>
      {picked.length > 0 && <SelectionBar programs={picked} oneTray={settings.oneTray} busy={programs.some(({ work }) => work)} t={t} orders={orders} onClose={() => setChosen(new Set())} />}
      {box}
      {open && <ProgramSide program={open} problem={problemOf(open)} oneTray={settings.oneTray} orders={orders} language={language} t={t} onMoney={onMoney} onClose={() => onDetails(null)} />}
    </>
  );
}
