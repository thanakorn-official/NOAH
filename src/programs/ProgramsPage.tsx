/** The programs on their shelves: what there is to do about them, and each with the one thing to do next with it. */
import { Badge, Button, Hint, Moai, Page, Pick, Progress, Section, Shelf, Stand, clock, useMarquee, type SelfUpdate } from "@noah/ui";
import { RefreshCw } from "@noah/ui/signs";
import { useState } from "react";
import { api, type Overview, type Problem, type Program } from "../api";
import { type Key, type Language, type T } from "../i18n";
import { Attention, FirstSteps } from "./Attention";
import { first, outdated, stance, status, wants, type Action } from "./model";
import { ICON, statueOf } from "./pictures";
import { ProgramSide } from "./ProgramSide";
import { SelectionBar } from "./SelectionBar";
import type { Orders } from "./usePrograms";

export function statusText(program: Program, t: T): string {
  const { key, percent } = status(program);
  return t(key, percent === undefined ? {} : { percent });
}

const LABEL: Record<Action, Key> = { open: "open", install: "install", update: "updateShort", link: "toGet" };

/** How much a statue has for one measure of its own. Both shelves are seen at once in a window of the usual height, and a
 *  higher one has larger statues. */
const UNIT = { extensions: "clamp(42px, 6dvh, 60px)", toolkits: "clamp(38px, 5.4dvh, 54px)" } as const;
/** The places of both shelves stand under each other: as many in a row as the longer one holds, each this wide at least. */
const PLACE = 136;
const MOST = 5;

/** A program on its shelf. Under its name is the one thing worth knowing about it now: what it asks for, that it is
 *  open, or else what it is for. */
function Place({ program, unit, chosen, language, t, onPick, onToggle, onDo }: {
  program: Program; unit: string; chosen: boolean; language: Language; t: T;
  onPick: (event: React.MouseEvent) => void; onToggle: () => void; onDo: (action: Action) => void;
}) {
  const { id, name, work, running } = program;
  const { percent } = status(program);
  const next = first(program);
  const want = wants(program);
  // Said with pauses: from the parts alone a screen reader makes one long word.
  const said = [name, running && t("state.running"), want ? t(want.key) : program.short[language]].filter(Boolean).join(", ");
  return (
    <Stand data-id={id} data-chosen={chosen ? "" : undefined} said={said} onPick={onPick}
      picture={<Moai of={statueOf(id)} unit={unit} state={stance(program)} filled={percent} />}
      text={<><b>{name}</b>{want ? <Badge tone={want.tone}>{t(want.key)}</Badge> : running ? <Badge dot tone="good">{t("state.running")}</Badge> : <small>{program.short[language]}</small>}</>}>
      {work ? <Progress text={statusText(program, t)} percent={percent} />
        : next ? <Button small kind={next === "open" ? "plain" : "soft"} icon={ICON[next]} aria-label={`${t(LABEL[next])} ${name}`} onClick={() => onDo(next)}>{t(LABEL[next])}</Button>
        : <small>{statusText(program, t)}</small>}
      <Pick name={t("choose", { name })} on={chosen} onChange={onToggle} />
    </Stand>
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

  /** From the shelf itself. What would close an open program, or needs the phone, is settled in the details. */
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
            <Shelf place={PLACE} most={MOST}>
              {programs.filter((program) => program.section === section).map((program) => (
                <Place key={program.id} program={program} unit={UNIT[section]} chosen={shown.has(program.id)} language={language} t={t}
                  onPick={(event) => click(program.id, event)} onToggle={() => toggle(program.id)} onDo={(action) => act(program, action)} />
              ))}
            </Shelf>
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
