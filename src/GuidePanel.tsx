/** Beside the island while nothing is chosen: at first how it works, later what there is to do with the programs. */
import { Button, Hint, Mark } from "@noah/ui";
import { Sparkles } from "lucide-react";
import type { Program } from "./api";
import type { Key, Language, T } from "./i18n";
import { outdated } from "./model";
import { markOf } from "./ProgramPanel";

const STEPS: ReadonlyArray<readonly [title: Key, text: Key]> = [["step.pick", "step.pickHint"], ["step.install", "step.installHint"], ["step.open", "step.openHint"]];

function Steps({ t }: { t: T }) {
  return (
    <ol className="steps" aria-label={t("steps")}>
      {STEPS.map(([title, text], index) => (
        <li key={title}>
          <b aria-hidden="true">{index + 1}</b>
          <div><h3>{t(title)}</h3><p>{t(text)}</p></div>
        </li>
      ))}
    </ol>
  );
}

function Mine({ title, programs, say, onPick }: { title: string; programs: Program[]; say: (program: Program) => string; onPick: (id: string) => void }) {
  if (programs.length === 0) return null;
  return (
    <section className="mine">
      <h3>{title}</h3>
      <ul>
        {programs.map((program) => (
          <li key={program.id}><button type="button" onClick={() => onPick(program.id)}><Mark of={markOf(program.id)} size={34} /><span>{program.name}<small>{say(program)}</small></span></button></li>
        ))}
      </ul>
    </section>
  );
}

export function GuidePanel({ programs, language, onPick, onAi, t }: { programs: Program[]; language: Language; onPick: (id: string) => void; onAi: () => void; t: T }) {
  const count = programs.filter(({ installed }) => installed).length;
  const newer = outdated(programs).all;
  const short = (program: Program) => program.short[language];
  return (
    <div className="guide">
      <h2>{t(count > 0 ? "guide.back" : "guide.welcome")}</h2>
      <p className="summary">{count > 0 ? t("guide.count", { count, all: programs.length }) : t("guide.lead")}</p>
      {count === 0 ? <Steps t={t} /> : (
        <>
          <Mine title={t("guide.update")} programs={newer} say={({ installed, latest }) => t("guide.fromTo", { from: installed ?? "", to: latest?.version ?? "" })} onPick={onPick} />
          <Mine title={t("guide.running")} programs={programs.filter((program) => program.running && !newer.includes(program))} say={short} onPick={onPick} />
          <Mine title={t("guide.more")} programs={programs.filter((program) => !program.installed && !program.soon)} say={short} onPick={onPick} />
          <Hint>{t("guide.many")}</Hint>
        </>
      )}
      <section className="notes">
        <h3>{t("guide.ai")}</h3>
        <p>{t("guide.aiHint")}</p>
        <Button kind="quiet" icon={Sparkles} onClick={onAi}>{t("page.ai")}</Button>
      </section>
    </div>
  );
}
